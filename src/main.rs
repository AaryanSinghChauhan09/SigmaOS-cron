// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(clippy::all)]
//! sigmaos-cron — Debian-style crontab validator, parser, and schedule matcher.

use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: sigmaos-cron <command> [args]\n\
commands:\n\
  validate <expr>                             validate 5-field cron expression or @shortcut\n\
  match <expr> <min> <hour> <dom> <mon> <dow> exit 0 if expression matches timestamp\n\
  parse <file>                                parse and validate crontab file\n\
  list [dir]                                  list cron.d files (default: /etc/cron.d)";

#[derive(Debug, PartialEq, Eq)]
enum Schedule {
    Shortcut(String),
    Fields([String; 5]),
}

fn validate_field(field: &str, min: u32, max: u32) -> Result<(), String> {
    if field.is_empty() {
        return Err("empty field".to_string());
    }
    for part in field.split(',') {
        if part.is_empty() {
            return Err(format!("empty list item in '{field}'"));
        }
        let (range_part, step_part) = match part.split_once('/') {
            Some((r, s)) => (r, Some(s)),
            None => (part, None),
        };
        if let Some(s) = step_part {
            let step: u32 = s
                .parse()
                .map_err(|_| format!("invalid step '{s}' in '{field}'"))?;
            if step == 0 || step > max {
                return Err(format!("step {step} out of range 1..={max} in '{field}'"));
            }
        }
        if range_part == "*" {
            continue;
        }
        if let Some((a, b)) = range_part.split_once('-') {
            let lo: u32 = a
                .parse()
                .map_err(|_| format!("invalid range start '{a}' in '{field}'"))?;
            let hi: u32 = b
                .parse()
                .map_err(|_| format!("invalid range end '{b}' in '{field}'"))?;
            if lo < min || hi > max || lo > hi {
                return Err(format!(
                    "range {lo}-{hi} out of bounds {min}..={max} in '{field}'"
                ));
            }
        } else {
            let val: u32 = range_part
                .parse()
                .map_err(|_| format!("invalid value '{range_part}' in '{field}'"))?;
            if val < min || val > max {
                return Err(format!(
                    "value {val} out of bounds {min}..={max} in '{field}'"
                ));
            }
        }
    }
    Ok(())
}

fn parse_schedule(expr: &str) -> Result<Schedule, String> {
    let trimmed = expr.trim();
    if trimmed.starts_with('@') {
        return match trimmed {
            "@reboot" | "@yearly" | "@annually" | "@monthly" | "@weekly" | "@daily"
            | "@midnight" | "@hourly" => Ok(Schedule::Shortcut(trimmed.to_string())),
            _ => Err(format!("unknown shortcut '{trimmed}'")),
        };
    }
    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    if parts.len() != 5 {
        return Err(format!(
            "expected 5 cron fields, got {} in '{trimmed}'",
            parts.len()
        ));
    }
    let bounds = [(0, 59), (0, 23), (1, 31), (1, 12), (0, 7)];
    for (part, (lo, hi)) in parts.iter().zip(bounds.iter()) {
        validate_field(part, *lo, *hi)?;
    }
    Ok(Schedule::Fields([
        parts[0].to_string(),
        parts[1].to_string(),
        parts[2].to_string(),
        parts[3].to_string(),
        parts[4].to_string(),
    ]))
}

fn field_matches(field: &str, value: u32, min: u32, is_dow: bool) -> bool {
    for part in field.split(',') {
        let (range_part, step) = match part.split_once('/') {
            Some((r, s)) => (r, s.parse::<u32>().unwrap_or(1)),
            None => (part, 1),
        };
        let check = |cand: u32| -> bool {
            let v = if is_dow && cand == 7 { 0 } else { cand };
            let target = if is_dow && value == 7 { 0 } else { value };
            v == target
        };
        if range_part == "*" {
            if value.saturating_sub(min).is_multiple_of(step) {
                return true;
            }
            continue;
        }
        if let Some((a, b)) = range_part.split_once('-') {
            if let (Ok(lo), Ok(hi)) = (a.parse::<u32>(), b.parse::<u32>()) {
                let mut cur = lo;
                while cur <= hi {
                    if check(cur) {
                        return true;
                    }
                    cur += step;
                }
            }
        } else if let Ok(v) = range_part.parse::<u32>() {
            if check(v) {
                return true;
            }
        }
    }
    false
}

fn schedule_matches(sched: &Schedule, min: u32, hour: u32, dom: u32, mon: u32, dow: u32) -> bool {
    match sched {
        Schedule::Shortcut(s) => match s.as_str() {
            "@hourly" => min == 0,
            "@daily" | "@midnight" => min == 0 && hour == 0,
            "@weekly" => min == 0 && hour == 0 && (dow == 0 || dow == 7),
            "@monthly" => min == 0 && hour == 0 && dom == 1,
            "@yearly" | "@annually" => min == 0 && hour == 0 && dom == 1 && mon == 1,
            "@reboot" => false,
            _ => false,
        },
        Schedule::Fields(f) => {
            field_matches(&f[0], min, 0, false)
                && field_matches(&f[1], hour, 0, false)
                && field_matches(&f[2], dom, 1, false)
                && field_matches(&f[3], mon, 1, false)
                && field_matches(&f[4], dow, 0, true)
        }
    }
}

fn is_env_assignment(line: &str) -> bool {
    if let Some((k, _)) = line.split_once('=') {
        let k = k.trim();
        !k.is_empty() && !k.contains(char::is_whitespace)
    } else {
        false
    }
}

fn cmd_parse(path: &Path) -> Result<usize, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut count = 0usize;
    for (idx, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || is_env_assignment(line) {
            continue;
        }
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let (sched_str, cmd_idx) = if tokens[0].starts_with('@') {
            (tokens[0].to_string(), 1)
        } else if tokens.len() >= 6 {
            (tokens[..5].join(" "), 5)
        } else {
            return Err(format!("line {}: invalid crontab entry '{line}'", idx + 1));
        };
        parse_schedule(&sched_str).map_err(|e| format!("line {}: {e}", idx + 1))?;
        if cmd_idx >= tokens.len() {
            return Err(format!("line {}: missing command", idx + 1));
        }
        println!("{sched_str}\t{}", tokens[cmd_idx..].join(" "));
        count += 1;
    }
    Ok(count)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "-h" | "--help" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        "validate" => {
            let Some(expr) = args.get(1) else {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            };
            match parse_schedule(expr) {
                Ok(_) => {
                    println!("valid: {expr}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-cron: invalid expression: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "match" => {
            if args.len() != 7 {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
            let sched = match parse_schedule(&args[1]) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("sigmaos-cron: {e}");
                    return ExitCode::from(2);
                }
            };
            let vals: Result<Vec<u32>, _> = args[2..7].iter().map(|s| s.parse::<u32>()).collect();
            let Ok(v) = vals else {
                eprintln!("sigmaos-cron: timestamp fields must be unsigned integers");
                return ExitCode::from(2);
            };
            if schedule_matches(&sched, v[0], v[1], v[2], v[3], v[4]) {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "parse" => {
            let Some(file) = args.get(1) else {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            };
            match cmd_parse(Path::new(file)) {
                Ok(n) => {
                    eprintln!("parsed {n} entry(ies)");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-cron: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "list" => {
            let dir = args.get(1).map(String::as_str).unwrap_or("/etc/cron.d");
            let entries = match fs::read_dir(dir) {
                Ok(rd) => rd,
                Err(e) => {
                    eprintln!("sigmaos-cron: {dir}: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let mut names: Vec<String> = entries
                .flatten()
                .filter_map(|e| e.file_name().into_string().ok())
                .filter(|n| !n.starts_with('.'))
                .collect();
            names.sort();
            for n in names {
                println!("{n}");
            }
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("sigmaos-cron: unknown command: {other}");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
