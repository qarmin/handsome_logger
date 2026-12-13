# Comparisons

Versions are the newest stable release on crates.io. "us" is handsome_logger 0.10.0; every row states what the other crate does out of the box (its own features included, no third-party crates).

### simplelog 0.12.2

The crate handsome_logger was forked from (commit `70f4dcb6c20de819b68a4c52988e850403f779db`). Not updated since March 2024.

| Feature | us | simplelog |
|---|---|---|
| Loggers: simple, terminal, write, combined | yes | yes |
| Colored terminal output | yes, any part of the message | partial, only the level |
| Format | yes, placeholder template (`[_time] [_level] [_msg]`, 11 placeholders) | partial, fixed layout with show/hide switches and a time format |
| Local time by default | yes | no, UTC; `set_time_offset_to_local` can fail in a multithreaded program |
| Level from `RUST_LOG` | yes, a single level | no |
| Filtering by module name or custom function | yes | partial, allow/ignore lists of module names only |
| File rotation and retention | yes, by size and/or time | no |
| Thread id, thread name, process id placeholders | yes | partial, thread id and name, no process id |

### env_logger 0.11.13

| Feature | us | env_logger |
|---|---|---|
| Level from `RUST_LOG` | partial, one level | yes, per-module directives and regex filter |
| Colored terminal output | yes | yes, level colors, custom styles in a format closure |
| Format | yes, placeholder template | partial, closure or a few switches (timestamp precision, module path, target) |
| Local time | yes | no, UTC only |
| Several outputs at once | yes, `CombinedLogger` | no, one target (stderr, stdout or a pipe) |
| Log to a file | yes | partial, only through a custom pipe |
| File rotation | yes | no |

### fern 0.7.1

| Feature | us | fern |
|---|---|---|
| Format | yes, placeholder template | yes, closure with full control |
| Colored terminal output | yes | yes, `fern::colors` for levels |
| Level per module | yes | yes, `level_for` |
| Several outputs at once | yes | yes, chained dispatchers |
| Timestamps | yes, built in | no, the closure has to format the time itself |
| File rotation | yes, by size and/or time with retention | partial, `DateBased` rolls by date, no size limit, no retention |
| Level from `RUST_LOG` | partial, one level | no |

### flexi_logger 0.32.1

| Feature | us | flexi_logger |
|---|---|---|
| Level from `RUST_LOG` | partial, one level | yes, module specification syntax |
| Format | yes, placeholder template | partial, formatter functions |
| File rotation and retention | yes, size and/or time | yes, size or time, number of files kept, compression |
| Colored terminal output | yes | yes, level colors (feature `colors`) |
| Asynchronous writing | no | yes, feature `async` |
| Specfile reloaded at runtime | no | yes, feature `specfile` |
| Several outputs at once | yes | yes, file plus duplicated stderr |
| Dependencies | small, rotation needs none | larger, many optional features |

### log4rs 1.4.0

| Feature | us | log4rs |
|---|---|---|
| Configuration | partial, code only | yes, YAML file reloaded at runtime plus code |
| File rotation and retention | yes, size and/or time | yes, size, time and on-start triggers, fixed window or delete roller |
| Format | yes, placeholder template | yes, pattern encoder (`{d} {l} {m}`), JSON encoder |
| Colored terminal output | yes, any part | partial, `{h(...)}` highlights by level |
| Level per module | partial, ignore lists | yes, per-logger levels |
| Level from `RUST_LOG` | partial, one level | no |
| Several outputs at once | yes | yes, appenders |

### tracing-subscriber 0.3.23 (`fmt`)

A different ecosystem: spans and structured fields instead of plain `log` messages (`log` records pass through `tracing-log`).

| Feature | us | tracing-subscriber |
|---|---|---|
| Plain `log` macros | yes | partial, needs `tracing-log` |
| Spans and structured fields | no | yes |
| Level and module filter from the environment | partial, one level | yes, `EnvFilter` |
| Colored terminal output | yes | yes, ANSI |
| Format | yes, placeholder template | partial, built-in formats (full, compact, pretty, JSON) or a custom `FormatEvent` |
| Local time | yes | partial, needs the `time` or `chrono` feature and a timer |
| File rotation | yes, built in | partial, `tracing-appender` (time based only) |
