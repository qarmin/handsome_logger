# handsome_logger

Library: a fast, configurable logger for the `log` crate, forked from simplelog.rs. Simple, terminal, write and combined loggers, custom formats and colors, filtering, file rotation. `README.md` has the feature list, `CHANGELOG.md` the history.

## Where things are

- `src/loggers/` the logger types, `src/config.rs` and `src/setup.rs` configuration and initialisation, `src/rotating_file/` file rotation, `src/common.rs` shared helpers.
- `examples/*` one small crate per use case (each is its own workspace and is run with `cargo run` inside its folder).
- `README.md` what it is, for whom, quick start.
- `CHANGELOG.md` user visible changes per version.

## Docs

- `docs/DECISIONS.md` design decisions with the reason for each, non-goals and open questions; read before changing the design.
- `docs/TODO.md` what is missing, to fix or to verify, grouped by area; read when picking the next task and update it in the same commit as the work.
- `docs/BEST_PRACTICES.md` how to use the libraries of this project optimally.
- `docs/COMPARISONS.md` feature matrix against similar applications or libraries, with exact versions.

## Workflow

Global rules apply. While editing run `just fix-noformat` and check only what the change touches; `just fix` and `just lint` before a commit. Lints come from `Cargo.toml` (suppress only with `#[expect(lint, reason = "...")]`).
