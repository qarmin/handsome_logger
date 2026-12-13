# Decisions

## Goals

- A fast, easy to use and configurable logger for the `log` facade.

## Design

- Forked from simplelog.rs (commit `70f4dcb6c20de819b68a4c52988e850403f779db`) and keeps its license: the formatting options of the original were too limited and the changes needed to fix that were too big for a patch.
- Each use case has its own small example crate in `examples/` (each is a separate workspace, run with `cargo run` inside its folder), so examples never affect the dependency graph of the library.
- File rotation lives in `src/rotating_file/` and is part of the crate, so applications need no second crate for it.

## Limitations

- The thread id is formatted through a workaround until `ThreadId::as_u64` is stable (see `docs/TODO.md`).
