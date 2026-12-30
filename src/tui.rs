//! `aello` with no arguments: pick a blueprint and run it here.
//!
//!   enter run · r resume · a add · e edit · d delete · A archive · p pull · L login · u update · ? docs · q quit

use crate::config::{self, Blueprint, Role};
use crate::{launch, notes, place, util};
use anyhow::{Context, Result};
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

enum Mode {
    List,
    /// The sessions, the highlighted one, what was said in it, and how many lines back from its end that is scrolled.
    Sessions(Vec<util::Session>, ListState, Vec<(bool, String)>, u16),
    Form(Form),
    ConfirmDelete,
    ConfirmArchive,
    Docs(usize, u16),
}

struct Form {
    /// None = adding.
    editing: Option<String>,
    fields: [String; 3], // name, model, persona
    role: Role,
    effort: usize, // index into config::EFFORTS
    focus: usize,  // 0..=4: fields, role, effort
    error: Option<String>,
}

const FIELD_LABELS: [&str; 3] = ["Name", "Model", "Persona"];

// The 0.2 palette: black with orange as the primary.
const BG: Color = Color::Rgb(0x0a, 0x0a, 0x0a);
const SURFACE: Color = Color::Rgb(0x14, 0x13, 0x13);
const SURFACE_HI: Color = Color::Rgb(0x24, 0x20, 0x1e);
const ORANGE: Color = Color::Rgb(0xff, 0xb5, 0x96);
const ORANGE_HOT: Color = Color::Rgb(0xff, 0x66, 0x00);
const AMBER: Color = Color::Rgb(0xff, 0xae, 0x00);
const TEXT: Color = Color::Rgb(0xe5, 0xe2, 0xe1);
const MUTED: Color = Color::Rgb(0xaa, 0x8a, 0x7d);
const DIM: Color = Color::Rgb(0x5a, 0x41, 0x36);
const ERR: Color = Color::Rgb(0xff, 0xb4, 0xab);
const GREEN: Color = Color::Rgb(0x4a, 0xff, 0x8a);

fn selected_style() -> Style {
    Style::new().bg(ORANGE_HOT).fg(Color::Black).add_modifier(Modifier::BOLD)
}

/// Bordered panel in the 0.2 style; modals use the raised fill.
fn panel(title: &str, raised: bool) -> Block<'static> {
    Block::bordered()
        .border_style(Style::new().fg(if raised { ORANGE_HOT } else { DIM }))
        .title(Span::styled(format!(" {title} "), Style::new().fg(ORANGE_HOT).add_modifier(Modifier::BOLD)))
        .style(Style::new().bg(if raised { SURFACE_HI } else { SURFACE }))
}

/// What waits on one env in one project.
#[derive(Default)]
struct Stats {
    /// Notes in the root inbox, by `## from` heading.
    notes: usize,
    /// Files an earlier /note-read moved into `inbox/` and left open.
    open: usize,
    handoff: bool,
    last: Option<SystemTime>,
}

fn stats(p: &Path, name: &str) -> Stats {
    let env = place::env_dir(p, name);
    let mut last = None;
    let dir = env.join("projects").join(place::encode_project_path(p));
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "jsonl")) {
            if let Ok(t) = e.metadata().and_then(|m| m.modified()) {
                last = last.max(Some(t));
            }
        }
    }
    Stats {
        notes: std::fs::read_to_string(p.join(format!("{name}.NOTE.md")))
            .map_or(0, |t| t.lines().filter(|l| l.starts_with("## from ")).count()),
        open: std::fs::read_dir(env.join("inbox")).map_or(0, |rd| rd.flatten().count()),
        handoff: place::handoff_path(p, name).exists(),
        last,
    }
}

/// What waits on a blueprint, across every project it is placed in.
struct Info {
    placed: Vec<PathBuf>,
    notes: usize,
    open: usize,
    handoff: bool,
    last: Option<SystemTime>,
}

fn info(name: &str, placed: Vec<PathBuf>) -> Info {
    let mut i = Info { placed: vec![], notes: 0, open: 0, handoff: false, last: None };
    for p in &placed {
        let s = stats(p, name);
        i.notes += s.notes;
        i.open += s.open;
        i.handoff |= s.handoff;
        i.last = i.last.max(s.last);
    }
    i.placed = placed;
    i
}

/// Every env in every project it is placed in, most recently used first.
fn everywhere(placed: &[(String, Vec<PathBuf>)]) -> Vec<(String, PathBuf, Stats)> {
    let mut rows: Vec<_> = placed
        .iter()
        .flat_map(|(n, ps)| ps.iter().map(|p| (n.clone(), p.clone())))
        .map(|(n, p)| {
            let s = stats(&p, &n);
            (n, p, s)
        })
        .collect();
    rows.sort_by_key(|a| std::cmp::Reverse(a.2.last));
    rows
}

/// "1 note", "4 notes".
fn count(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

/// The footer's key hints, wrapped so none is cut off at `width` columns.
fn key_lines(keys: &str, width: u16) -> Vec<Line<'static>> {
    let mut lines = vec![Line::default()];
    for k in keys.split(" · ") {
        let (key, label) = k.split_once(' ').unwrap_or((k, ""));
        let hint = format!(" [{key}] {}  ", label.to_uppercase());
        if lines.last().is_some_and(|l| l.width() > 0 && l.width() + hint.len() > width as usize) {
            lines.push(Line::default());
        }
        if let Some(l) = lines.last_mut() {
            l.push_span(Span::styled(hint, Style::new().fg(MUTED)));
        }
    }
    lines
}

/// "now", "5m", "3h", "2d", "3w".
fn ago(t: SystemTime, now: SystemTime) -> String {
    let s = now.duration_since(t).map_or(0, |d| d.as_secs());
    match s {
        0..=59 => "now".into(),
        60..=3599 => format!("{}m", s / 60),
        3600..=86_399 => format!("{}h", s / 3600),
        86_400..=604_799 => format!("{}d", s / 86_400),
        _ => format!("{}w", s / 604_800),
    }
}

/// `~/work/x` for a path under home.
fn tilde(p: &Path) -> String {
    match config::home_dir().and_then(|h| p.strip_prefix(h).ok()) {
        Some(rest) => format!("~/{}", rest.display()),
        None => p.display().to_string(),
    }
}

struct App {
    project: PathBuf,
    blueprints: Vec<Blueprint>,
    infos: Vec<Info>,
    /// Every placement of every blueprint, for the left panel.
    everywhere: Vec<(String, PathBuf, Stats)>,
    /// false shows only the blueprints placed here (all when none are). Toggled with F.
    show_all: bool,
    list: ListState,
    mode: Mode,
    status: String,
    /// A release newer than this binary, for the header.
    newer: Option<String>,
}

/// What the loop must do outside the alternate screen.
enum Action {
    Run(String, launch::Resume),
    Login,
    /// Name, and the project whose env to archive when the selected blueprint is
    /// placed here (None archives by the registry's only placement).
    Archive(String, Option<PathBuf>),
    Update,
    Pull,
}

pub fn run() -> Result<()> {
    const NO_TERMINAL: &str = "aello with no arguments opens the TUI, which needs a terminal; see aello --help";
    // Before the update check and anything drawn, so `aello | cat` gets nothing on stdout.
    use std::io::IsTerminal;
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        anyhow::bail!(NO_TERMINAL);
    }
    let mut app = App {
        project: std::env::current_dir()?,
        blueprints: vec![],
        infos: vec![],
        everywhere: vec![],
        show_all: false,
        list: ListState::default().with_selected(Some(0)),
        mode: Mode::List,
        status: String::new(),
        newer: crate::update::newer(),
    };
    app.reload()?;
    loop {
        let mut term = ratatui::try_init()
            .inspect_err(|_| {
                // Restoring a terminal never set up writes its escape codes to stdout.
                if ratatui::crossterm::terminal::is_raw_mode_enabled().unwrap_or(false) {
                    ratatui::restore()
                }
            })
            .context(NO_TERMINAL)?;
        let action = app.event_loop(&mut term);
        ratatui::restore();
        let outcome = match action? {
            None => return Ok(()),
            Some(Action::Run(name, resume)) => crate::run(&name, resume, None, &[]).map(|c| format!("{name} exited ({c})")),
            Some(Action::Login) => crate::login().map(|saved| if saved { "Login saved." } else { "Login cancelled: nothing saved." }.into()),
            Some(Action::Archive(name, project)) => crate::archive::archive(&name, project, true)
                .map(|_| format!("Archived '{name}'. aello unarchive {name} brings it back.")),
            Some(Action::Pull) => crate::pull(None).map(|_| "Pulled: the envs of this repo are here now.".into()),
            Some(Action::Update) => match crate::update::run(false) {
                Ok(Some(exe)) => restart(&exe),
                Ok(None) => Ok("Already the newest version.".into()),
                Err(e) => Err(e),
            },
        };
        // What the action printed on the way to failing stays readable until enter.
        if let Err(e) = &outcome {
            print!("error: {e:#}\npress enter to go back to aello ");
            std::io::stdout().flush().ok();
            let _ = std::io::stdin().read_line(&mut String::new());
        }
        app.status = outcome.unwrap_or_else(|e| format!("error: {e:#}").replace('\n', " "));
        // A picker opened before the action would list the sessions as they were.
        app.mode = Mode::List;
        app.reload()?;
    }
}

/// Replace this process with the freshly installed binary, back in the TUI.
/// Windows can't exec, so it runs the new one and exits with its code.
fn restart(exe: &Path) -> Result<String> {
    let mut cmd = std::process::Command::new(exe);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        Err(cmd.exec()).context("could not restart aello")
    }
    #[cfg(windows)]
    {
        let status = cmd.status().context("could not restart aello")?;
        std::process::exit(status.code().unwrap_or(1));
    }
}

impl App {
    fn reload(&mut self) -> Result<()> {
        let all = config::load()?.blueprints;
        let project = &self.project;
        // Once per blueprint: for one never placed, this walks home.
        let placed: Vec<_> = all.iter().map(|b| (b.name.clone(), notes::placements(&b.name, project))).collect();
        self.everywhere = everywhere(&placed);
        self.blueprints = visible(all, self.show_all, |b| place::env_dir(project, &b.name).exists());
        self.infos = self
            .blueprints
            .iter()
            .filter_map(|b| placed.iter().find(|(n, _)| *n == b.name))
            .map(|(n, ps)| info(n, ps.clone()))
            .collect();
        let max = self.blueprints.len().saturating_sub(1);
        self.list.select(Some(self.list.selected().unwrap_or(0).min(max)));
        Ok(())
    }

    fn selected(&self) -> Option<&Blueprint> {
        self.list.selected().and_then(|i| self.blueprints.get(i))
    }

    fn event_loop(&mut self, term: &mut DefaultTerminal) -> Result<Option<Action>> {
        loop {
            term.draw(|f| self.draw(f))?;
            let Event::Key(key) = event::read()? else { continue };
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match self.on_key(key) {
                Ok(Some(Some(a))) => return Ok(Some(a)),
                Ok(Some(None)) => return Ok(None),
                Ok(None) => {}
                Err(e) => self.status = format!("error: {e:#}"),
            }
        }
    }

    /// Some(None) quits, Some(Some(a)) leaves the screen to do `a`.
    fn on_key(&mut self, key: KeyEvent) -> Result<Option<Option<Action>>> {
        let code = key.code;
        // Ctrl+C quits; no other Ctrl chord runs its plain key. Only exactly CONTROL:
        // Windows reports AltGr characters as CONTROL|ALT, and those must still type.
        if key.modifiers == KeyModifiers::CONTROL {
            return Ok((code == KeyCode::Char('c')).then_some(None));
        }
        match &mut self.mode {
            Mode::List => match code {
                KeyCode::Char('q') | KeyCode::Esc => return Ok(Some(None)),
                KeyCode::Down | KeyCode::Char('j') => self.list.select_next(),
                KeyCode::Up | KeyCode::Char('k') => self.list.select_previous(),
                KeyCode::Enter => {
                    if let Some(b) = self.selected() {
                        return Ok(Some(Some(Action::Run(b.name.clone(), launch::Resume::No))));
                    }
                }
                KeyCode::Char('r') => {
                    if let Some(b) = self.selected() {
                        let s = util::sessions(&place::env_dir(&self.project, &b.name), &self.project);
                        if s.is_empty() {
                            self.status = format!("{} has no sessions in this project", b.name);
                        } else {
                            let said = util::conversation(&s[0].path);
                            self.mode = Mode::Sessions(s, ListState::default().with_selected(Some(0)), said, 0);
                        }
                    }
                }
                KeyCode::Char('a') => {
                    self.mode = Mode::Form(Form {
                        editing: None,
                        fields: [String::new(), "opus".into(), "coder".into()],
                        role: Role::Maintainer,
                        effort: 2,
                        focus: 0,
                        error: None,
                    })
                }
                KeyCode::Char('e') => {
                    if let Some(b) = self.selected() {
                        self.mode = Mode::Form(Form {
                            editing: Some(b.name.clone()),
                            fields: [b.name.clone(), b.model.clone(), b.claude_md.clone().unwrap_or("none".into())],
                            role: b.role,
                            effort: config::EFFORTS.iter().position(|e| *e == b.effort).unwrap_or(2),
                            focus: 1,
                            error: None,
                        })
                    }
                }
                KeyCode::Char('d') if self.selected().is_some() => self.mode = Mode::ConfirmDelete,
                KeyCode::Char('A') if self.selected().is_some() => self.mode = Mode::ConfirmArchive,
                KeyCode::Char('L') => return Ok(Some(Some(Action::Login))),
                KeyCode::Char('p') => return Ok(Some(Some(Action::Pull))),
                KeyCode::Char('u') => return Ok(Some(Some(Action::Update))),
                KeyCode::Char('?') => self.mode = Mode::Docs(0, 0),
                KeyCode::Char('F') => {
                    self.show_all = !self.show_all;
                    self.reload()?;
                }
                _ => {}
            },
            Mode::Sessions(sessions, state, said, back) => match code {
                KeyCode::Esc | KeyCode::Char('q') => self.mode = Mode::List,
                KeyCode::Down | KeyCode::Char('j') | KeyCode::Up | KeyCode::Char('k') => {
                    let at = state.selected().unwrap_or(0);
                    let to = match code {
                        KeyCode::Down | KeyCode::Char('j') => (at + 1).min(sessions.len() - 1),
                        _ => at.saturating_sub(1),
                    };
                    if to != at {
                        state.select(Some(to));
                        (*said, *back) = (util::conversation(&sessions[to].path), 0);
                    }
                }
                KeyCode::PageUp => *back = back.saturating_add(10),
                KeyCode::PageDown => *back = back.saturating_sub(10),
                KeyCode::Enter => {
                    let id = state.selected().and_then(|i| sessions.get(i)).map(|s| s.id.clone());
                    if let (Some(id), Some(b)) = (id, self.selected()) {
                        return Ok(Some(Some(Action::Run(b.name.clone(), launch::Resume::Id(id)))));
                    }
                }
                _ => {}
            },
            Mode::ConfirmDelete => {
                if code == KeyCode::Char('y') {
                    if let Some(name) = self.selected().map(|b| b.name.clone()) {
                        let mut cfg = config::load()?;
                        cfg.blueprints.retain(|b| b.name != name);
                        config::save(&cfg)?;
                        notes::forget_placements(&name);
                        self.status = format!("Removed '{name}' (env dirs left on disk)");
                        self.reload()?;
                    }
                }
                self.mode = Mode::List;
            }
            Mode::ConfirmArchive => {
                let name = self.selected().map(|b| b.name.clone());
                // The TUI is in one project: archive the env here when the blueprint is
                // placed here, so a blueprint placed in several projects is not a dead end.
                let project = name
                    .as_ref()
                    .filter(|n| place::env_dir(&self.project, n).exists())
                    .map(|_| self.project.clone());
                self.mode = Mode::List;
                if let (KeyCode::Char('y'), Some(name)) = (code, name) {
                    return Ok(Some(Some(Action::Archive(name, project))));
                }
            }
            Mode::Docs(i, scroll) => match code {
                KeyCode::Esc | KeyCode::Char('q') => self.mode = Mode::List,
                KeyCode::Tab | KeyCode::Right => (*i, *scroll) = ((*i + 1) % crate::docs::DOCS.len(), 0),
                KeyCode::Down | KeyCode::Char('j') => *scroll = scroll.saturating_add(1),
                KeyCode::Up | KeyCode::Char('k') => *scroll = scroll.saturating_sub(1),
                KeyCode::PageDown | KeyCode::Char(' ') => *scroll = scroll.saturating_add(20),
                KeyCode::PageUp => *scroll = scroll.saturating_sub(20),
                _ => {}
            },
            Mode::Form(form) => match code {
                KeyCode::Esc => self.mode = Mode::List,
                KeyCode::Tab | KeyCode::Down => form.focus = (form.focus + 1) % 5,
                KeyCode::BackTab | KeyCode::Up => form.focus = (form.focus + 4) % 5,
                KeyCode::Left | KeyCode::Right | KeyCode::Char(' ') if form.focus == 4 => {
                    let n = config::EFFORTS.len();
                    form.effort = (form.effort + if code == KeyCode::Left { n - 1 } else { 1 }) % n;
                }
                KeyCode::Left | KeyCode::Right | KeyCode::Char(' ') if form.focus == 3 => {
                    let n = Role::ALL.len();
                    let i = Role::ALL.iter().position(|r| *r == form.role).unwrap_or(0);
                    let step = if code == KeyCode::Left { n - 1 } else { 1 };
                    form.role = Role::ALL[(i + step) % n];
                }
                KeyCode::Backspace if form.focus < 3 => {
                    form.fields[form.focus].pop();
                }
                KeyCode::Char(c) if form.focus < 3 => form.fields[form.focus].push(c),
                KeyCode::Enter => match save_form(form) {
                    Ok(msg) => {
                        // A new blueprint isn't placed anywhere yet; show it.
                        self.show_all |= form.editing.is_none();
                        self.status = msg;
                        self.mode = Mode::List;
                        self.reload()?;
                    }
                    Err(e) => form.error = Some(format!("{e:#}")),
                },
                _ => {}
            },
        }
        Ok(None)
    }

    fn draw(&mut self, f: &mut Frame) {
        f.render_widget(Block::new().style(Style::new().bg(BG)), f.area());
        let keys = match self.mode {
            Mode::List => "enter run · r resume · a add · e edit · d delete · A archive · F all/here · p pull · L login · u update · ? docs · q quit",
            Mode::Sessions(..) => "enter resume · up/down session · pgup/pgdn scroll its messages · esc back",
            Mode::Form(_) => "tab next field · left/right role, effort · enter save · esc cancel",
            Mode::ConfirmDelete => "y delete · any other key cancels",
            Mode::ConfirmArchive => "y archive · any other key cancels",
            Mode::Docs(..) => "up/down scroll · tab next doc · esc back",
        };
        let keys = key_lines(keys, f.area().width);
        let [header, body, detail, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(3),
            Constraint::Length(8),
            Constraint::Length(1 + keys.len() as u16),
        ])
        .areas(f.area());
        f.render_widget(
            Line::from(vec![
                Span::styled(" A E L L O", Style::new().fg(ORANGE_HOT).add_modifier(Modifier::BOLD)),
                Span::styled(format!("  v{}  ", env!("CARGO_PKG_VERSION")), Style::new().fg(DIM)),
                Span::styled(self.newer.as_ref().map(|v| format!("{v} is out: u updates  ")).unwrap_or_default(), Style::new().fg(ORANGE)),
                Span::styled(self.project.display().to_string(), Style::new().fg(MUTED)),
            ]),
            header,
        );

        let now = SystemTime::now();
        let items: Vec<ListItem> = self
            .blueprints
            .iter()
            .zip(&self.infos)
            .map(|(b, i)| {
                let here = place::env_dir(&self.project, &b.name).exists();
                let mut waiting = vec![];
                if i.notes > 0 {
                    waiting.push(count(i.notes, "note"));
                }
                if i.handoff {
                    waiting.push("handoff".into());
                }
                ListItem::new(Line::from(vec![
                    Span::styled(if here { "here " } else { "     " }, Style::new().fg(GREEN)),
                    Span::styled(format!("{:<21.21} ", b.name), Style::new().fg(TEXT).add_modifier(Modifier::BOLD)),
                    Span::styled(format!("{:<7} ", b.model), Style::new().fg(AMBER)),
                    Span::styled(format!("{:<7}", b.effort), Style::new().fg(MUTED)),
                    Span::styled(format!("{:<13}", b.role.as_str()), Style::new().fg(TEXT)),
                    Span::styled(format!("{:<12}", waiting.join(" ")), Style::new().fg(ORANGE)),
                    Span::styled(i.last.map(|t| ago(t, now)).unwrap_or_default(), Style::new().fg(MUTED)),
                ]))
            })
            .collect();
        let list = List::new(items)
            .block(panel(if self.show_all { "ALL BLUEPRINTS" } else { "BLUEPRINTS" }, false))
            .highlight_style(selected_style())
            .highlight_symbol("> ");
        let [left, right] = Layout::horizontal([Constraint::Length(65), Constraint::Min(40)]).areas(body);
        let rows: Vec<ListItem> = self
            .everywhere
            .iter()
            .map(|(name, p, s)| {
                let mut waiting = vec![];
                if s.notes > 0 {
                    waiting.push(count(s.notes, "note"));
                }
                if s.open > 0 {
                    waiting.push(format!("{} open", s.open));
                }
                if s.handoff {
                    waiting.push("handoff".into());
                }
                let dir = p.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
                ListItem::new(Line::from(vec![
                    Span::styled(if p == &self.project { "here " } else { "     " }, Style::new().fg(GREEN)),
                    Span::styled(format!("{:<19.19} ", name), Style::new().fg(TEXT).add_modifier(Modifier::BOLD)),
                    Span::styled(format!("{:<14.14} ", dir), Style::new().fg(MUTED)),
                    Span::styled(format!("{:<17}", waiting.join(" ")), Style::new().fg(ORANGE)),
                    Span::styled(s.last.map(|t| ago(t, now)).unwrap_or_default(), Style::new().fg(MUTED)),
                ]))
            })
            .collect();
        f.render_widget(List::new(rows).block(panel("ALL ENVS · BY LAST SESSION", false)), left);
        f.render_stateful_widget(list, right, &mut self.list);
        self.draw_detail(f, detail, now);

        let mut lines = vec![Line::from(Span::styled(format!(" {}", self.status), Style::new().fg(ORANGE)))];
        lines.extend(keys);
        f.render_widget(Paragraph::new(lines), footer);

        match &mut self.mode {
            Mode::List => {}
            Mode::Sessions(sessions, state, said, back) => {
                let page = body.union(detail);
                let [area, below] =
                    Layout::vertical([Constraint::Length((sessions.len() as u16 + 2).min(8)), Constraint::Min(0)]).areas(page);
                let items: Vec<ListItem> = sessions
                    .iter()
                    .map(|s| ListItem::new(format!("{} UTC  {}", util::format_utc(s.modified), s.title)))
                    .collect();
                f.render_widget(Clear, page);
                f.render_stateful_widget(
                    List::new(items)
                        .block(panel("RESUME A SESSION", true))
                        .highlight_style(selected_style()),
                    area,
                    state,
                );
                let mut lines = vec![];
                for (user, text) in said.iter() {
                    let (who, color) = if *user { ("you", ORANGE_HOT) } else { ("claude", AMBER) };
                    lines.push(Line::from(Span::styled(who, Style::new().fg(color).add_modifier(Modifier::BOLD))));
                    lines.extend(text.lines().map(|l| Line::from(l).fg(TEXT)));
                    lines.push(Line::default());
                }
                lines.pop();
                let block = panel("LAST MESSAGES", false);
                let inner = block.inner(below);
                // Scrolling counts in u16, so only the tail that wraps into that many lines is kept.
                let mut wrapped = 0;
                let keep = lines
                    .iter()
                    .rev()
                    .take_while(|l| {
                        wrapped += Paragraph::new((*l).clone()).wrap(Wrap { trim: false }).line_count(inner.width);
                        wrapped <= u16::MAX as usize
                    })
                    .count();
                lines.drain(..lines.len() - keep);
                let text = Paragraph::new(lines).wrap(Wrap { trim: false });
                // Opens at the end: the lines that don't fit are above, and `back` scrolls up into them.
                let above = u16::try_from(text.line_count(inner.width)).unwrap_or(u16::MAX).saturating_sub(inner.height);
                *back = (*back).min(above);
                f.render_widget(text.scroll((above - *back, 0)).block(block), below);
            }
            Mode::ConfirmDelete => {
                let name = self.selected().map(|b| b.name.clone()).unwrap_or_default();
                let text = Paragraph::new(format!("Remove blueprint '{name}'? (y/N)\nEnv dirs stay on disk."))
                    .wrap(Wrap { trim: false })
                    .block(panel("DELETE", true));
                // As tall as the wrapped text, borders included, over the detail pane too on a short terminal.
                let w = body.width * 7 / 10;
                let h = u16::try_from(text.line_count(w.saturating_sub(2))).unwrap_or(u16::MAX);
                let area = body.union(detail).centered(Constraint::Length(w), Constraint::Length(h));
                f.render_widget(Clear, area);
                f.render_widget(text, area);
            }
            Mode::ConfirmArchive => {
                let name = self.selected().map(|b| b.name.clone()).unwrap_or_default();
                let dest = crate::archive::dir().map(|d| tilde(&d.join(&name))).unwrap_or_default();
                let text = Paragraph::new(format!("Archive '{name}'? (y/N)\nThe blueprint goes; its env dir, notes and transcripts move to {dest}/."))
                    .wrap(Wrap { trim: false })
                    .block(panel("ARCHIVE", true));
                // As tall as the wrapped text, borders included.
                let w = body.width * 7 / 10;
                let h = u16::try_from(text.line_count(w.saturating_sub(2))).unwrap_or(u16::MAX);
                let area = body.union(detail).centered(Constraint::Length(w), Constraint::Length(h));
                f.render_widget(Clear, area);
                f.render_widget(text, area);
            }
            Mode::Docs(i, scroll) => {
                let (slug, text) = crate::docs::DOCS[*i];
                let page = body.union(detail);
                let block = panel(&slug.to_uppercase(), false);
                // Scroll counts lines, so clamp it to the wrapped text: without this a few
                // PgDn presses past the end leave an empty page (and as many PgUps to return).
                let inner = block.inner(page);
                let above = u16::try_from(
                    Paragraph::new(text).wrap(Wrap { trim: false }).line_count(inner.width),
                )
                .unwrap_or(u16::MAX)
                .saturating_sub(inner.height);
                *scroll = (*scroll).min(above);
                f.render_widget(Clear, page);
                f.render_widget(
                    Paragraph::new(text).wrap(Wrap { trim: false }).scroll((*scroll, 0)).block(block),
                    page,
                );
            }
            Mode::Form(form) => {
                let mut lines: Vec<Line> = FIELD_LABELS
                    .iter()
                    .enumerate()
                    .map(|(i, label)| field_line(label, &form.fields[i], form.focus == i))
                    .collect();
                lines.push(field_line("Role", &format!("< {} >", form.role.as_str()), form.focus == 3));
                lines.push(Line::from(format!("{:10}{}", "", form.role.describe())).fg(MUTED));
                lines.push(field_line("Effort", &format!("< {} >", config::EFFORTS[form.effort]), form.focus == 4));
                lines.push(Line::from(""));
                lines.push(Line::from("  Model: default, opus, sonnet, haiku, fable or claude-*").fg(MUTED));
                lines.push(Line::from("Persona: coder, none, custom or a file path").fg(MUTED));
                if let Some(e) = &form.error {
                    lines.push(Line::from(e.as_str()).fg(ERR));
                }
                let title = if form.editing.is_some() { "EDIT BLUEPRINT" } else { "ADD BLUEPRINT" };
                let text = Paragraph::new(lines).wrap(Wrap { trim: false }).block(panel(title, true));
                // As tall as the wrapped text, borders included, over the whole screen: at 80x24 the body
                // pane alone hid Effort and the error.
                let w = f.area().width * 7 / 10;
                let h = u16::try_from(text.line_count(w.saturating_sub(2))).unwrap_or(u16::MAX);
                let area = f.area().centered(Constraint::Length(w), Constraint::Length(h));
                f.render_widget(Clear, area);
                f.render_widget(text, area);
            }
        }
    }
}

impl App {
    /// The selected blueprint: persona, mirror, where it is placed and what waits there, last sessions.
    fn draw_detail(&self, f: &mut Frame, area: Rect, now: SystemTime) {
        let Some(i) = self.list.selected().filter(|i| *i < self.blueprints.len()) else { return };
        let (b, info) = (&self.blueprints[i], &self.infos[i]);
        let label = |s: &str| Span::styled(if s.is_empty() { "          ".into() } else { format!("{s:>8}: ") }, Style::new().fg(MUTED));
        let mut lines = vec![
            Line::from(vec![label("persona"), Span::styled(b.claude_md.clone().unwrap_or("none".into()), Style::new().fg(TEXT))]),
            Line::from(vec![
                label("mirror"),
                Span::styled(
                    match &b.mirror_root {
                        Some(r) => format!("{r}/{}/", b.name),
                        None => format!("claude-internal/{}/ in each project", b.name),
                    },
                    Style::new().fg(TEXT),
                ),
            ]),
        ];
        if info.placed.is_empty() {
            lines.push(Line::from(vec![label("placed"), Span::styled("nowhere yet", Style::new().fg(MUTED))]));
        }
        for (n, p) in info.placed.iter().enumerate() {
            let mut parts = vec![tilde(p)];
            if p == &self.project {
                parts.push("here".into());
            }
            let notes = std::fs::read_to_string(p.join(format!("{}.NOTE.md", b.name)))
                .map_or(0, |t| t.lines().filter(|l| l.starts_with("## from ")).count());
            if notes > 0 {
                parts.push(count(notes, "note"));
            }
            if place::handoff_path(p, &b.name).exists() {
                parts.push("handoff waiting".into());
            }
            lines.push(Line::from(vec![label(if n == 0 { "placed" } else { "" }), Span::styled(parts.join(" · "), Style::new().fg(TEXT))]));
        }
        if info.open > 0 {
            lines.push(Line::from(vec![label(""), Span::styled(format!("{} taken note file(s) still open in inbox/", info.open), Style::new().fg(ORANGE))]));
        }
        let mut sessions: Vec<(PathBuf, util::Session)> = info
            .placed
            .iter()
            .flat_map(|p| util::sessions(&place::env_dir(p, &b.name), p).into_iter().map(move |s| (p.clone(), s)))
            .collect();
        sessions.sort_by_key(|a| std::cmp::Reverse(a.1.modified));
        for (n, (p, s)) in sessions.iter().take(2).enumerate() {
            let where_ = if info.placed.len() > 1 { format!(" ({})", p.file_name().map(|f| f.to_string_lossy()).unwrap_or_default()) } else { String::new() };
            let when = match ago(s.modified, now) {
                a if a == "now" => a,
                a => format!("{a} ago"),
            };
            lines.push(Line::from(vec![
                label(if n == 0 { "sessions" } else { "" }),
                Span::styled(format!("{when:>8}{where_}  "), Style::new().fg(MUTED)),
                Span::styled(if s.title.is_empty() { s.id.clone() } else { s.title.clone() }, Style::new().fg(TEXT)),
            ]));
        }
        f.render_widget(Paragraph::new(lines).block(panel(&b.name.to_uppercase(), false)), area);
    }
}

fn field_line<'a>(label: &'a str, value: &str, focused: bool) -> Line<'a> {
    let style = if focused { selected_style() } else { Style::new().fg(TEXT) };
    Line::from(vec![Span::styled(format!("{label:>8}: "), Style::new().fg(MUTED)), Span::styled(format!("{value} "), style)])
}

/// The blueprints placed here, or all of them when `show_all` or none are.
fn visible(all: Vec<Blueprint>, show_all: bool, placed: impl Fn(&Blueprint) -> bool) -> Vec<Blueprint> {
    if show_all || !all.iter().any(&placed) {
        return all;
    }
    all.into_iter().filter(placed).collect()
}

fn save_form(form: &Form) -> Result<String> {
    let [name, model, persona] = &form.fields;
    let (name, persona) = (name.trim(), persona.trim());
    // A new name follows today's rule; an edited one may be an older version's.
    if form.editing.is_none() {
        config::validate_name(name)?;
    } else {
        config::validate_stored_name(name)?;
    }
    let model = config::validate_model(model)?;
    let persona = config::persona_spec(persona)?;
    place::resolve_persona(&persona)?;
    let mut cfg = config::load()?;
    match &form.editing {
        None => {
            if let Some(other) = cfg.find_name_conflict(name) {
                anyhow::bail!("'{name}' collides with '{other}'");
            }
            cfg.blueprints.push(Blueprint {
                name: name.into(),
                model,
                agent: "claude".into(),
                claude_md: Some(persona.clone()),
                role: form.role,
                effort: config::EFFORTS[form.effort].into(),
                mirror_root: None,
            });
        }
        Some(old) => {
            if name != old {
                anyhow::bail!("rename from the CLI so the env dir moves too: aello edit {old} --rename {name}");
            }
            let bp = cfg.blueprints.iter_mut().find(|b| &b.name == old).ok_or_else(|| anyhow::anyhow!("'{old}' is gone"))?;
            bp.model = model;
            bp.claude_md = Some(persona);
            bp.role = form.role;
            bp.effort = config::EFFORTS[form.effort].into();
        }
    }
    config::save(&cfg)?;
    Ok(format!("Saved '{name}'."))
}

#[cfg(test)]
mod tests {
    #[test]
    fn ago_is_coarse() {
        let now = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
        let at = |s: u64| now - std::time::Duration::from_secs(s);
        assert_eq!(super::ago(at(30), now), "now");
        assert_eq!(super::ago(at(5 * 60), now), "5m");
        assert_eq!(super::ago(at(3 * 3600 + 59), now), "3h");
        assert_eq!(super::ago(at(2 * 86_400), now), "2d");
        assert_eq!(super::ago(at(21 * 86_400), now), "3w");
    }

    #[test]
    fn detail_says_now_not_now_ago() {
        use super::{App, Info, Mode};
        let project = tempfile::tempdir().unwrap();
        let dir = crate::place::env_dir(project.path(), "demo").join("projects").join(crate::place::encode_project_path(project.path()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("fresh.jsonl"), r#"{"type":"user","message":{"role":"user","content":"ask 0"}}"#).unwrap();
        let old = dir.join("old.jsonl");
        std::fs::write(&old, r#"{"type":"user","message":{"role":"user","content":"ask old"}}"#).unwrap();
        let five_min = std::time::SystemTime::now() - std::time::Duration::from_secs(5 * 60 + 5);
        std::fs::File::options().write(true).open(&old).unwrap().set_modified(five_min).unwrap();
        let demo = crate::config::Blueprint {
            name: "demo".into(),
            model: "opus".into(),
            agent: "claude".into(),
            claude_md: None,
            role: crate::config::Role::Maintainer,
            effort: "high".into(),
            mirror_root: None,
        };
        let mut app = App {
            project: project.path().into(),
            blueprints: vec![demo],
            infos: vec![Info { placed: vec![project.path().into()], notes: 0, open: 0, handoff: false, last: None }],
            everywhere: vec![],
            show_all: false,
            list: ratatui::widgets::ListState::default().with_selected(Some(0)),
            mode: Mode::List,
            status: String::new(),
            newer: None,
        };
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 24)).unwrap();
        term.draw(|f| app.draw(f)).unwrap();
        let screen = term.backend().to_string();
        assert!(screen.contains("now  ask 0") && !screen.contains("now ago"), "{screen}");
        assert!(screen.contains("5m ago  ask old"), "{screen}");
    }

    #[test]
    fn capital_a_asks_before_it_archives_the_selected_blueprint() {
        use super::{Action, App, Mode};
        use ratatui::crossterm::event::{KeyCode, KeyEvent};
        let demo = crate::config::Blueprint {
            name: "demo".into(),
            model: "opus".into(),
            agent: "claude".into(),
            claude_md: None,
            role: crate::config::Role::Maintainer,
            effort: "high".into(),
            mirror_root: None,
        };
        let mut app = App {
            project: "/p".into(),
            blueprints: vec![demo],
            infos: vec![],
            everywhere: vec![],
            show_all: false,
            list: ratatui::widgets::ListState::default().with_selected(Some(0)),
            mode: Mode::List,
            status: String::new(),
            newer: None,
        };
        let press = |app: &mut App, c| app.on_key(KeyEvent::from(KeyCode::Char(c))).unwrap();
        assert!(press(&mut app, 'A').is_none());
        assert!(matches!(app.mode, Mode::ConfirmArchive));
        assert!(press(&mut app, 'n').is_none(), "any other key cancels");
        assert!(matches!(app.mode, Mode::List));
        press(&mut app, 'A');
        assert!(matches!(press(&mut app, 'y'), Some(Some(Action::Archive(n, _))) if n == "demo"));
    }

    /// `A`/`y` archives the env in the project the TUI is in; otherwise `aello archive`
    /// would refuse a blueprint placed in more than one project with "pass --project".
    #[test]
    fn archive_carries_the_current_project_when_its_env_is_here() {
        use super::{Action, App, Mode};
        use ratatui::crossterm::event::{KeyCode, KeyEvent};
        let project = tempfile::tempdir().unwrap();
        let demo = crate::config::Blueprint {
            name: "demo".into(),
            model: "opus".into(),
            agent: "claude".into(),
            claude_md: None,
            role: crate::config::Role::Maintainer,
            effort: "high".into(),
            mirror_root: None,
        };
        let app = |project: &std::path::Path| App {
            project: project.into(),
            blueprints: vec![demo.clone()],
            infos: vec![],
            everywhere: vec![],
            show_all: false,
            list: ratatui::widgets::ListState::default().with_selected(Some(0)),
            mode: Mode::List,
            status: String::new(),
            newer: None,
        };
        let archive = |app: &mut App| {
            app.on_key(KeyEvent::from(KeyCode::Char('A'))).unwrap();
            app.on_key(KeyEvent::from(KeyCode::Char('y'))).unwrap()
        };
        // No env here: let the registry pick the only placement (or say it cannot).
        assert!(matches!(archive(&mut app(project.path())), Some(Some(Action::Archive(n, None))) if n == "demo"));
        std::fs::create_dir(project.path().join(".claude-env-demo")).unwrap();
        assert!(matches!(
            archive(&mut app(project.path())),
            Some(Some(Action::Archive(n, Some(p)))) if n == "demo" && p == project.path()
        ));
    }

    /// Scrolling the bundled docs must stop at the last wrapped line, not run off into
    /// an empty page (a few PgDn presses used to leave nothing to read).
    #[test]
    fn docs_scroll_stops_at_the_end() {
        use super::{App, Mode};
        use ratatui::crossterm::event::{KeyCode, KeyEvent};
        let mut app = App {
            project: "/p".into(),
            blueprints: vec![],
            infos: vec![],
            everywhere: vec![],
            show_all: false,
            list: ratatui::widgets::ListState::default(),
            mode: Mode::Docs(2, 0), // docs/skills.md
            status: String::new(),
            newer: None,
        };
        for _ in 0..50 {
            app.on_key(KeyEvent::from(KeyCode::Char(' '))).unwrap();
        }
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 24)).unwrap();
        term.draw(|f| app.draw(f)).unwrap();
        let screen = term.backend().to_string();
        assert!(screen.contains("as one.") && screen.contains("counts"), "the last page is shown:\n{screen}");
        let Mode::Docs(_, scroll) = app.mode else { panic!("still reading the docs") };
        assert!(scroll < 50 * 20, "scroll was clamped to the text: {scroll}");
        // A single PgDn back still shows text; scrolling up from the top does not underflow.
        for _ in 0..60 {
            app.on_key(KeyEvent::from(KeyCode::PageUp)).unwrap();
        }
        term.draw(|f| app.draw(f)).unwrap();
        let screen = term.backend().to_string();
        assert!(screen.contains("Every env is seeded with four skills"), "the first page is back:\n{screen}");
    }

    #[test]
    fn confirmations_show_their_whole_text() {
        use super::{App, Info, Mode};
        use ratatui::crossterm::event::{KeyCode, KeyEvent};
        let demo = crate::config::Blueprint {
            name: "demo".into(),
            model: "opus".into(),
            agent: "claude".into(),
            claude_md: None,
            role: crate::config::Role::Maintainer,
            effort: "high".into(),
            mirror_root: None,
        };
        let mut app = App {
            project: "/p".into(),
            blueprints: vec![demo],
            infos: vec![Info { placed: vec![], notes: 0, open: 0, handoff: false, last: None }],
            everywhere: vec![],
            show_all: false,
            list: ratatui::widgets::ListState::default().with_selected(Some(0)),
            mode: Mode::List,
            status: String::new(),
            newer: None,
        };
        for (w, h) in [(80, 24), (60, 20)] {
            let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
            let mut press = |app: &mut App, c| {
                app.on_key(KeyEvent::from(KeyCode::Char(c))).unwrap();
                term.draw(|f| app.draw(f)).unwrap();
                term.backend().to_string()
            };
            let screen = press(&mut app, 'd');
            assert!(screen.contains("Remove blueprint 'demo'? (y/N)") && screen.contains("Env dirs stay on disk"), "{w}x{h}:\n{screen}");
            press(&mut app, 'n');
            let screen = press(&mut app, 'A');
            // Not "/demo/.": on Windows the archive path ends in `\demo`.
            assert!(screen.contains("Archive 'demo'?") && screen.contains("transcripts") && screen.contains("demo/."), "{w}x{h}:\n{screen}");
            press(&mut app, 'n');
        }
        // A short terminal: the question takes the detail pane's rows too.
        for (w, h) in [(80, 12), (40, 12)] {
            let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
            app.on_key(KeyEvent::from(KeyCode::Char('d'))).unwrap();
            term.draw(|f| app.draw(f)).unwrap();
            let screen = term.backend().to_string();
            assert!(screen.contains("(y/N)") && screen.contains("Env dirs stay on disk"), "{w}x{h}:\n{screen}");
            app.on_key(KeyEvent::from(KeyCode::Char('n'))).unwrap();
        }
        // A 30-character name: the question wraps, nothing is cut.
        let long = "abcdefghijklmnopqrstuvwxyz0123";
        app.blueprints[0].name = long.into();
        for (w, h) in [(80, 24), (60, 20)] {
            let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
            app.on_key(KeyEvent::from(KeyCode::Char('d'))).unwrap();
            term.draw(|f| app.draw(f)).unwrap();
            let screen = term.backend().to_string();
            assert!(screen.contains(&format!("'{long}'?")) && screen.contains("(y/N)") && screen.contains("Env dirs stay on disk"), "{w}x{h}:\n{screen}");
            app.on_key(KeyEvent::from(KeyCode::Char('n'))).unwrap();
        }
    }

    #[test]
    fn key_hints_wrap_to_the_terminal_width() {
        let keys = "enter run · r resume · a add · e edit · d delete";
        let wide = super::key_lines(keys, 200);
        assert_eq!(wide.len(), 1);
        let narrow = super::key_lines(keys, 30);
        assert_eq!(narrow.len(), 3, "{narrow:?}");
        assert!(narrow.iter().all(|l| l.width() <= 30), "{narrow:?}");
        let joined: String = narrow.iter().map(|l| l.to_string()).collect();
        assert_eq!(joined, wide[0].to_string(), "no hint is lost");

        let mut app = super::App {
            project: "/p".into(),
            blueprints: vec![],
            infos: vec![],
            everywhere: vec![],
            show_all: false,
            list: ratatui::widgets::ListState::default(),
            mode: super::Mode::List,
            status: String::new(),
            newer: None,
        };
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 24)).unwrap();
        term.draw(|f| app.draw(f)).unwrap();
        let screen = term.backend().to_string();
        assert!(screen.contains("[enter] RUN") && screen.contains("[q] QUIT"), "{screen}");
    }

    #[test]
    fn blueprint_row_keeps_columns_apart() {
        use super::{App, Info, Mode};
        let long = crate::config::Blueprint {
            name: "a-very-long-blueprint-name-of-38-chars".into(),
            model: "claude-sonnet-4-5-20250929".into(),
            agent: "claude".into(),
            claude_md: None,
            role: crate::config::Role::Maintainer,
            effort: "high".into(),
            mirror_root: None,
        };
        let mut app = App {
            project: "/p".into(),
            blueprints: vec![long],
            infos: vec![Info { placed: vec![], notes: 0, open: 0, handoff: false, last: None }],
            everywhere: vec![],
            show_all: false,
            list: ratatui::widgets::ListState::default().with_selected(Some(0)),
            mode: Mode::List,
            status: String::new(),
            newer: None,
        };
        for (w, h) in [(150, 30), (80, 24)] {
            let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
            term.draw(|f| app.draw(f)).unwrap();
            let screen = term.backend().to_string();
            assert!(!screen.contains("charsclaude") && !screen.contains("20250929high"), "{w}x{h}:\n{screen}");
            assert!(screen.contains("a-very-long-blueprint claude-"), "{w}x{h}:\n{screen}");
        }
    }

    #[test]
    fn r_shows_the_end_of_the_highlighted_sessions_conversation() {
        use super::{Action, App, Info, Mode};
        use ratatui::crossterm::event::{KeyCode, KeyEvent};
        let project = tempfile::tempdir().unwrap();
        let dir = crate::place::env_dir(project.path(), "demo").join("projects").join(crate::place::encode_project_path(project.path()));
        std::fs::create_dir_all(&dir).unwrap();
        let asks: Vec<String> = (1..=40).map(|n| format!(r#"{{"type":"user","message":{{"role":"user","content":"ask {n}"}}}}"#)).collect();
        std::fs::write(dir.join("newer.jsonl"), asks.join("\n")).unwrap();
        let older = dir.join("older.jsonl");
        let reply = r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"its last reply"}]}}"#;
        std::fs::write(&older, format!("{}\n{reply}\n", asks[0])).unwrap();
        std::fs::File::options().write(true).open(&older).unwrap().set_modified(std::time::UNIX_EPOCH).unwrap();
        let demo = crate::config::Blueprint {
            name: "demo".into(),
            model: "opus".into(),
            agent: "claude".into(),
            claude_md: None,
            role: crate::config::Role::Maintainer,
            effort: "high".into(),
            mirror_root: None,
        };
        let mut app = App {
            project: project.path().into(),
            blueprints: vec![demo],
            infos: vec![Info { placed: vec![], notes: 0, open: 0, handoff: false, last: None }],
            everywhere: vec![],
            show_all: false,
            list: ratatui::widgets::ListState::default().with_selected(Some(0)),
            mode: Mode::List,
            status: String::new(),
            newer: None,
        };
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 24)).unwrap();
        let mut press = |app: &mut App, code, times| {
            let mut left = None;
            for _ in 0..times {
                left = app.on_key(KeyEvent::from(code)).unwrap();
            }
            term.draw(|f| app.draw(f)).unwrap();
            (term.backend().to_string(), left)
        };

        let (screen, _) = press(&mut app, KeyCode::Char('r'), 1);
        assert!(screen.contains("you") && screen.contains("ask 40") && !screen.contains("ask 35"), "opens at the end:\n{screen}");
        assert!(screen.contains(" UTC  ask 1"), "times say they are UTC:\n{screen}");
        let (screen, _) = press(&mut app, KeyCode::PageUp, 1);
        assert!(screen.contains("ask 32") && !screen.contains("ask 40"), "{screen}");
        let (screen, _) = press(&mut app, KeyCode::PageDown, 1);
        assert!(screen.contains("ask 40"), "{screen}");
        let (screen, _) = press(&mut app, KeyCode::PageUp, 20);
        assert!(screen.contains("ask 2 "), "{screen}");
        let (screen, _) = press(&mut app, KeyCode::PageDown, 1);
        assert!(!screen.contains("ask 2 "), "scrolling past the start is not kept:\n{screen}");

        let (screen, _) = press(&mut app, KeyCode::Char('j'), 1);
        assert!(screen.contains("claude") && screen.contains("its last reply") && !screen.contains("ask 8"), "{screen}");
        let (_, left) = press(&mut app, KeyCode::Enter, 1);
        assert!(matches!(left, Some(Some(Action::Run(n, crate::launch::Resume::Id(id)))) if n == "demo" && id == "older"));
    }

    #[test]
    fn r_opens_at_the_end_of_a_very_long_session() {
        use super::{App, Info, Mode};
        use ratatui::crossterm::event::{KeyCode, KeyEvent};
        let project = tempfile::tempdir().unwrap();
        let dir = crate::place::env_dir(project.path(), "demo").join("projects").join(crate::place::encode_project_path(project.path()));
        std::fs::create_dir_all(&dir).unwrap();
        // Three wrapped lines each: past what Paragraph::scroll's u16 can reach.
        let asks: Vec<String> = (1..=30_000).map(|n| format!(r#"{{"type":"user","message":{{"role":"user","content":"ask {n}"}}}}"#)).collect();
        std::fs::write(dir.join("long.jsonl"), asks.join("\n")).unwrap();
        let demo = crate::config::Blueprint {
            name: "demo".into(),
            model: "opus".into(),
            agent: "claude".into(),
            claude_md: None,
            role: crate::config::Role::Maintainer,
            effort: "high".into(),
            mirror_root: None,
        };
        let mut app = App {
            project: project.path().into(),
            blueprints: vec![demo],
            infos: vec![Info { placed: vec![], notes: 0, open: 0, handoff: false, last: None }],
            everywhere: vec![],
            show_all: false,
            list: ratatui::widgets::ListState::default().with_selected(Some(0)),
            mode: Mode::List,
            status: String::new(),
            newer: None,
        };
        app.on_key(KeyEvent::from(KeyCode::Char('r'))).unwrap();
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 24)).unwrap();
        term.draw(|f| app.draw(f)).unwrap();
        let screen = term.backend().to_string();
        assert!(screen.contains("ask 30000"), "{screen}");
    }

    #[test]
    fn d_then_y_forgets_the_blueprints_placements() {
        use super::{App, Mode};
        use ratatui::crossterm::event::{KeyCode, KeyEvent};
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("AELLO_CONFIG_DIR", dir.path());
        let demo = crate::config::Blueprint {
            name: "demo".into(),
            model: "opus".into(),
            agent: "claude".into(),
            claude_md: None,
            role: crate::config::Role::Maintainer,
            effort: "high".into(),
            mirror_root: None,
        };
        crate::config::save(&crate::config::Config { blueprints: vec![demo.clone()], ..Default::default() }).unwrap();
        let registry = dir.path().join("placements.json");
        std::fs::write(&registry, r#"{"demo": ["/p"], "other": ["/p"]}"#).unwrap();
        let mut app = App {
            project: "/p".into(),
            blueprints: vec![demo],
            infos: vec![],
            everywhere: vec![],
            show_all: false,
            list: ratatui::widgets::ListState::default().with_selected(Some(0)),
            mode: Mode::List,
            status: String::new(),
            newer: None,
        };
        for c in ['d', 'y'] {
            app.on_key(KeyEvent::from(KeyCode::Char(c))).unwrap();
        }
        assert!(crate::config::load().unwrap().blueprints.is_empty());
        let reg = std::fs::read_to_string(&registry).unwrap();
        assert!(!reg.contains("\"demo\"") && reg.contains("\"other\""), "{reg}");
    }

    #[test]
    fn control_keys_do_not_trigger_actions() {
        use super::{App, Mode};
        use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        let demo = crate::config::Blueprint {
            name: "demo".into(),
            model: "opus".into(),
            agent: "claude".into(),
            claude_md: None,
            role: crate::config::Role::Maintainer,
            effort: "high".into(),
            mirror_root: None,
        };
        let mut app = App {
            project: "/p".into(),
            blueprints: vec![demo],
            infos: vec![],
            everywhere: vec![],
            show_all: false,
            list: ratatui::widgets::ListState::default().with_selected(Some(0)),
            mode: Mode::List,
            status: String::new(),
            newer: None,
        };
        let ctrl = |c| KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL);
        for c in ['d', 'a', 'u', 'p'] {
            assert!(app.on_key(ctrl(c)).unwrap().is_none(), "ctrl+{c}");
            assert!(matches!(app.mode, Mode::List), "ctrl+{c}");
        }
        assert!(matches!(app.on_key(ctrl('c')).unwrap(), Some(None)), "ctrl+c quits");
    }

    #[test]
    fn visible_shows_placed_here_else_all() {
        let all: Vec<_> = ["a", "b", "c"]
            .map(|n| crate::config::Blueprint {
                name: n.into(),
                model: "opus".into(),
                agent: "claude".into(),
                claude_md: None,
                role: crate::config::Role::Maintainer,
                effort: "high".into(),
                mirror_root: None,
            })
            .into();
        let names = |v: Vec<crate::config::Blueprint>| v.into_iter().map(|b| b.name).collect::<Vec<_>>();
        assert_eq!(names(super::visible(all.clone(), false, |b| b.name == "b")), ["b"]);
        assert_eq!(names(super::visible(all.clone(), true, |b| b.name == "b")), ["a", "b", "c"]);
        assert_eq!(names(super::visible(all, false, |_| false)), ["a", "b", "c"]);
    }
}
