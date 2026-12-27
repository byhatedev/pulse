# pulse

Pulse is an experimental terminal system monitor written in Rust. It aims to
keep resource use low and display essential metrics in a monochrome interface.

## v0.1

The dashboard shows host and OS information, uptime, overall CPU utilization,
memory use, and space used on each mounted disk. Readings refresh once a
second. CPU usage appears after the first interval.

The CPU sparkline shows up to 60 recent samples on a fixed 0–100% scale.
Utilization turns amber at 75% and red at 90%. Set `NO_COLOR=1` for monochrome
output. CPU and memory stack below 66 columns. The minimum view is 30×4.

Use the up and down arrows to scroll when the dashboard exceeds the terminal
height. Press `q`, `Esc`, or `Ctrl+C` to quit and restore the terminal.

## Development

With Rust and Cargo installed (tested with Rust 1.94.1), run

```sh
cargo build --locked
cargo run --locked
```

The entry point is in `src/main.rs`. The remaining modules handle
application state and Crossterm events (`app.rs`), sysinfo sampling
(`metrics.rs`), and Ratatui rendering (`ui.rs`).

## License

Pulse is licensed under the [GNU General Public License, version 3 only](LICENSE).
