# SigmaOS-cron

Cron expression tooling for SigmaOS — validates 5-field cron
expressions and `@shortcut`s, matches expressions against timestamps,
and parses/lists crontab files. Currently a **validation/parsing
tool**, not a crontab editor: there is no add/edit/remove command yet.

- **Category:** System
- **Kind:** system_tool
- **Language:** Rust (`src/main.rs`)

## CLI

```
sigmaos-cron validate <expr>                              # 5-field expr or @shortcut
sigmaos-cron match <expr> <min> <hour> <dom> <mon> <dow>   # exit 0 if expr matches
sigmaos-cron parse <file>                                 # parse + validate crontab
sigmaos-cron list [dir]                                   # list cron.d files (default /etc/cron.d)
sigmaos-cron -h|--help
```

`validate_field` enforces per-field min/max, `*`/`,`/ranges/steps;
`match` takes the five timestamp components as separate args.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## See Also

- `sigmaos-doctor` — system health diagnostics
- `sigmaos-settings` — desktop settings hub
- [SigmaOS-cron-scheduling](https://github.com/AaryanSinghChauhan09/SigmaOS-cron-scheduling) — scheduling conventions
