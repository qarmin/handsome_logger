# TODO

## Lints to fix gradually

These clippy lints are set to `allow` in `Cargo.toml` because they fire in code that predates the lint set. Fix the sites, then delete the line from the list (counts are from the time of adoption).

- `indexing_slicing`: 10 sites
- `inline_always`: 7 sites
- `unwrap_used`: 5 sites
- `string_slice`: 3 sites

## Code comments

Open `TODO` / `FIXME` comments in the sources (resolve them, then remove the comment).

- `src/loggers/logging.rs:81` change this to simple `thread::current().id().as_u64()` when will be stabilized
