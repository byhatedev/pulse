mod app;
mod metrics;
mod ui;

fn main() -> std::io::Result<()> {
    ratatui::run(app::run)
}
