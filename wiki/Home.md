# SigmaOS-cron

Crontab manager — list/edit/add/remove entries, system cron.d inspection, expr validation.

**Status:** Stable · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `scheduling`
- **Depends on:** none declared
- **Test evidence:** `bash -n clean; list verified`

## Overview

Crontab management for SigmaOS — ships **two** tools:

1. `sigmaos-cron` (bash) — the user-facing crontab manager; wraps the
   system `crontab` binary (sudo for other users' crontabs).
2. `sigmaos-cron` (Rust, `src/main.rs`) — a standalone cron-expression
   **validator/matcher** that does not touch the system crontab.

- **Category:** System
- **Kind:** system_tool

## Bash CLI (`sigmaos-cron` script)

```
sigmaos-cron list [user] [--json]  # list crontab (default: current user)
sigmaos-cron edit [user]           # edit crontab in $EDITOR
sigmaos-cron add 'EXPR' 'CMD'      # append "EXPR CMD" to your crontab
sigmaos-cron remove PATTERN        # delete lines matching regex PATTERN
sigmaos-cron system-list [--json]  # list /etc/cron.d + cron.{daily,hourly,weekly,monthly}
sigmaos-cron -h|--help
```

`EXPR` must be a standard 5-field cron expression (`min hour dom mon
dow`); `cron_expr_ok` validates field count and allowed characters
(`[0-9*,/-]` plus spaces). `add`/`remove` operate on the current user's
crontab; other users require sudo. `--json` emits machine-readable
output (`{"user","entries":[{schedule,command}|{raw}]}` for `list`;
`{"cron_d","cron_dirs"}` for `system-list`).

## Rust CLI (`cargo run` / installed binary)

```
sigmaos-cron validate <expr>                              # 5-field expr or @shortcut
sigmaos-cron match <expr> <min> <hour> <dom> <mon> <dow>   # exit 0 if expr matches
sigmaos-cron parse <file>                                 # parse + validate crontab
sigmaos-cron list [dir]                                   # list cron.d files (default /etc/cron.d)
```

## Build & Test

```sh
cargo build && cargo test
bash -n sigmaos-cron
./sigmaos-cron --help
```

## What's next

- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- `sigmaos-doctor` — system health diagnostics
- `sigmaos-settings` — desktop settings hub
- [SigmaOS-cron](https://github.com/AaryanSinghChauhan09/SigmaOS-cron) — scheduling conventions

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-cron)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
