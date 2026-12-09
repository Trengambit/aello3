//! `aello statusline`: one line under the prompt, rendered from the payload
//! Claude Code pipes in. Plan limits exist only there, so that's all it reads.
//!
//!   Opus 5.5 · high · ctx 16% · 5h 38% (4h12m) · 7d 41% (3d12h)
//!
//! Context and the plan limits turn amber at 70% and red at 90%. A window the
//! plan does not have (verified Ultra has no 5-hour one), or one whose reset
//! time has passed, is simply absent.
//! `cache cold` means the next prompt re-sends the whole context at full price.

use std::io::Read;

pub fn run() -> anyhow::Result<()> {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input)?;
    let v: serde_json::Value = serde_json::from_str(&input).unwrap_or_default();
    println!("{}", render(&v, now()));
    Ok(())
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

fn render(v: &serde_json::Value, now: i64) -> String {
    let mut top = vec![];
    if let Some(m) = v["model"]["display_name"].as_str() {
        top.push(m.to_string());
    }
    if let Some(e) = v["effort"]["level"].as_str() {
        top.push(e.to_string());
    }
    if let Some(p) = v["context_window"]["used_percentage"].as_f64() {
        top.push(tint(p, format!("ctx {p:.0}%")));
    }
    for (key, label) in [("five_hour", "5h"), ("seven_day", "7d")] {
        let l = &v["rate_limits"][key];
        if l["resets_at"].as_i64().is_some_and(|t| t <= now) {
            continue;
        }
        if let Some(p) = l["used_percentage"].as_f64() {
            let reset = l["resets_at"].as_i64().map(|t| format!(" ({})", left(t - now))).unwrap_or_default();
            top.push(tint(p, format!("{label} {p:.0}%{reset}")));
        }
    }
    if v["prompt_cache"]["warm"].as_bool() == Some(false) {
        top.push("\x1b[33mcache cold\x1b[0m".to_string());
    }

    top.join(" · ")
}

/// Plain below 70%, amber from 70%, red from 90%.
fn tint(pct: f64, text: String) -> String {
    match pct.round() {
        p if p >= 90.0 => format!("\x1b[31m{text}\x1b[0m"),
        p if p >= 70.0 => format!("\x1b[33m{text}\x1b[0m"),
        _ => text,
    }
}

/// Time until a reset: "4m", "1h12m", "2d3h".
fn left(secs: i64) -> String {
    let (d, h, m) = (secs / 86_400, secs % 86_400 / 3600, secs % 3600 / 60);
    if d > 0 {
        format!("{d}d{h}h")
    } else if h > 0 {
        format!("{h}h{m:02}m")
    } else {
        format!("{m}m")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_payload() {
        let v = serde_json::json!({
            "model": {"display_name": "Opus 5.5"},
            "effort": {"level": "high"},
            "context_window": {"used_percentage": 16},
            "rate_limits": {
                "five_hour": {"used_percentage": 38, "resets_at": 1790932800},
                "seven_day": {"used_percentage": 41, "resets_at": 1791223200}
            }
        });
        assert_eq!(render(&v, 1790917633), "Opus 5.5 · high · ctx 16% · 5h 38% (4h12m) · 7d 41% (3d12h)");
        assert_eq!(render(&serde_json::json!({}), 0), "");
        let cold = serde_json::json!({"model": {"display_name": "Opus"}, "prompt_cache": {"warm": false}});
        assert_eq!(render(&cold, 0), "Opus · \x1b[33mcache cold\x1b[0m");
        // Verified Ultra: no five_hour window, only the weekly one.
        let ultra = serde_json::json!({"rate_limits": {"seven_day": {"used_percentage": 41, "resets_at": 1791223200}}});
        assert_eq!(render(&ultra, 1790917633), "7d 41% (3d12h)");
        // A window whose reset has passed is gone, stale percentage and all.
        let reset = serde_json::json!({"rate_limits": {
            "five_hour": {"used_percentage": 97, "resets_at": 3900 - 3700},
            "seven_day": {"used_percentage": 41, "resets_at": 3900}
        }});
        assert_eq!(render(&reset, 3900), "");
    }

    #[test]
    fn tints_from_70_and_90() {
        assert_eq!(tint(69.4, "x".into()), "x");
        assert_eq!(tint(70.0, "x".into()), "\x1b[33mx\x1b[0m");
        assert_eq!(tint(90.0, "x".into()), "\x1b[31mx\x1b[0m");
        // By the percent as shown: 69.6 reads 70%, 89.5 reads 90%.
        assert_eq!(tint(69.6, "x".into()), "\x1b[33mx\x1b[0m");
        assert_eq!(tint(89.5, "x".into()), "\x1b[31mx\x1b[0m");
    }
}
