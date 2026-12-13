# Best practices

- Start with `handsome_logger::init()`: it is the short form of `TermLogger::init(Config::default(), TerminalMode::Mixed, ColorChoice::Auto)`; move to an explicit `Config` only when the format has to change.
- Use `CombinedLogger` for terminal plus file output; give each logger its own minimum level (for example terminal from Info, file from Debug).
- For long-running programs use the built-in rotation by size and/or time with a retention count instead of an external tool; it needs no additional dependencies.
- Control the level from the environment (`RUST_LOG=error ./app`) rather than recompiling, and filter noisy third-party crates by module name or with your own filter function.
- Local time offset is the default; disable it when logs from several machines are merged.
