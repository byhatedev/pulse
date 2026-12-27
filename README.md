# pulse

Pulse is an experimental terminal system monitor written in Rust. It aims to
keep resource use low and display essential metrics in a monochrome interface.

## Development

The project is at the scaffold stage. The binary prints its version and exits.
Live metrics and the terminal interface are still to come.

With Rust and Cargo installed (tested with Rust 1.94.1), run

```sh
cargo build --locked
cargo run --locked
```

The entry point is in `src/main.rs`. The remaining modules reserve space for
application state and Crossterm events (`app.rs`), sysinfo sampling
(`metrics.rs`), and Ratatui rendering (`ui.rs`).

## License

Pulse is licensed under the [GNU General Public License, version 3 only](LICENSE).
