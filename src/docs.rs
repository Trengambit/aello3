//! `aello docs`: the docs/ pages, bundled into the binary.

use anyhow::{bail, Result};
use std::io::Write;

pub const DOCS: &[(&str, &str)] = &[
    ("guide", include_str!("../docs/guide.md")),
    ("reference", include_str!("../docs/reference.md")),
    ("skills", include_str!("../docs/skills.md")),
    ("troubleshooting", include_str!("../docs/troubleshooting.md")),
];

pub fn title(body: &str) -> &str {
    body.lines().next().unwrap_or("").trim_start_matches("# ")
}

pub fn cmd(name: Option<&str>) -> Result<()> {
    // Not println!: it panics when the reader (`| head`) has gone.
    let mut out = std::io::stdout().lock();
    match name {
        None => {
            let w = DOCS.iter().map(|(s, _)| s.len()).max().unwrap_or(0);
            for (slug, body) in DOCS {
                writeln!(out, "  {slug:<w$}  {}", title(body))?;
            }
            writeln!(out, "\naello docs <name> prints one.")?;
        }
        Some(n) => match DOCS.iter().find(|(s, _)| *s == n) {
            Some((_, body)) => write!(out, "{body}")?,
            None => bail!("no doc '{n}' — try: {}", DOCS.iter().map(|d| d.0).collect::<Vec<_>>().join(", ")),
        },
    }
    Ok(())
}
