use crate::metrics::Metrics;
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::Sparkline,
};
use std::env;

#[derive(Clone, Copy)]
struct Palette {
    secondary: Style,
    amber: Style,
    red: Style,
}

impl Palette {
    fn detect() -> Self {
        let colors = if env::var_os("NO_COLOR").is_some_and(|s| !s.is_empty())
            || env::var("TERM").as_deref() == Ok("dumb")
        {
            0
        } else {
            crossterm::style::available_color_count()
        };
        let plain = Style::default();
        match colors {
            0..8 => Self {
                secondary: plain.dim(),
                amber: plain.bold(),
                red: plain.bold().underlined(),
            },
            8..256 => Self {
                secondary: plain.dim(),
                amber: plain.yellow(),
                red: plain.red(),
            },
            _ => Self {
                secondary: plain.fg(Color::Indexed(67)),
                amber: plain.fg(Color::Indexed(214)),
                red: plain.fg(Color::Indexed(203)),
            },
        }
    }

    fn level(self, percent: f64) -> Style {
        if percent >= 90.0 {
            self.red
        } else if percent >= 75.0 {
            self.amber
        } else {
            Style::default()
        }
    }
}

fn uptime(seconds: u64) -> String {
    format!(
        "{}d {:02}:{:02}:{:02}",
        seconds / 86400,
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60
    )
}

fn size(bytes: u64) -> String {
    let mut value = bytes as f64;
    for unit in ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"] {
        if value < 1024.0 {
            return format!("{value:.1} {unit}");
        }
        value /= 1024.0;
    }
    unreachable!()
}

fn usage(used: u64, total: u64) -> (Option<f64>, String) {
    if total == 0 {
        return (None, "Unavailable".into());
    }
    (
        Some(100.0 * used as f64 / total as f64),
        format!("{} / {}", size(used), size(total)),
    )
}

fn pair<'a>(mut left: Line<'a>, right: Line<'a>, width: usize) -> Line<'a> {
    left.push_span(" ".repeat(width.saturating_sub(left.width() + right.width())));
    left.spans.extend(right.spans);
    left
}

fn value(percent: Option<f64>, p: Palette) -> Span<'static> {
    match percent {
        Some(n) => Span::styled(format!("{n:5.1}%"), p.level(n).bold()),
        None => Span::styled("     —", p.secondary),
    }
}

fn bar(percent: Option<f64>, width: usize, p: Palette) -> Line<'static> {
    let n = percent.unwrap_or_default().clamp(0.0, 100.0);
    let filled = (n * width as f64 / 100.0).round() as usize;
    Line::from(vec![
        Span::styled("━".repeat(filled), p.level(n)),
        Span::styled("─".repeat(width - filled), p.secondary.dim()),
    ])
}

fn panel(
    label: &str,
    percent: Option<f64>,
    detail: String,
    width: usize,
    p: Palette,
) -> [Line<'static>; 3] {
    [
        pair(
            Line::from(label.to_owned().bold()),
            value(percent, p).into(),
            width,
        ),
        bar(percent, width, p),
        Line::from(Span::styled(detail, p.secondary)),
    ]
}

// Wrap at terminal cell boundaries, including wide mount names.
fn wrap(rows: &mut Vec<Line<'static>>, text: &str, width: usize, style: Style) {
    let mut part = String::new();
    for ch in text.chars().filter(|ch| !ch.is_control()) {
        part.push(ch);
        if Span::raw(&part).width() > width {
            part.pop();
            rows.push(Line::styled(part, style));
            part = ch.to_string();
        }
    }
    rows.push(Line::styled(part, style));
}

fn storage(rows: &mut Vec<Line<'static>>, m: &Metrics, w: usize, p: Palette) {
    rows.push(pair(
        Line::from("Storage".bold()),
        Span::styled("used / total", p.secondary).into(),
        w,
    ));
    rows.push(Line::styled("─".repeat(w), p.secondary.dim()));
    if m.disks.list().is_empty() {
        rows.push(Line::styled("No disks detected", p.secondary));
    }
    for disk in &m.disks {
        let name = disk.mount_point().display().to_string();
        let total = disk.total_space();
        let (percent, detail) = usage(total.saturating_sub(disk.available_space()), total);
        let label_width = Span::raw(&name).width();
        if w >= 62 && label_width <= 12 {
            // Reserve 14 cells for the mount, 8 for utilization and 27 for capacities.
            let mut line = pair(name.into(), Line::default(), 14);
            line.spans.extend(bar(percent, w - 14 - 8 - 27, p).spans);
            line.push_span("  ");
            line.push_span(value(percent, p));
            rows.push(pair(line, Span::styled(detail, p.secondary).into(), w));
        } else {
            if label_width + 8 > w {
                wrap(rows, &name, w, Style::default());
                rows.push(pair(value(percent, p).into(), bar(percent, w - 8, p), w));
                rows.push(Line::styled(detail, p.secondary));
            } else {
                rows.extend(panel(&name, percent, detail, w, p));
            }
        }
    }
}

pub fn draw(frame: &mut Frame, m: &Metrics, scroll: &mut usize) {
    let area = frame.area();
    if area.width < 30 || area.height < 4 {
        let hint = if area.width >= 20 {
            "Resize to 30×4 min."
        } else if area.width >= 6 {
            "Resize"
        } else {
            "↔"
        };
        if !area.is_empty() {
            frame.render_widget(Line::from(hint).centered(), area);
        }
        return;
    }
    let p = Palette::detect();
    let width = (area.width - if area.width >= 64 { 4 } else { 2 }).min(116);
    let w = usize::from(width);
    let x = area.x + (area.width - width) / 2;
    let row = |y| Rect::new(x, y, width, 1);
    let top = area.y + u16::from(area.height >= 18);
    let brand = Line::from(vec![
        "pulse".bold(),
        Span::styled(concat!("  v", env!("CARGO_PKG_VERSION")), p.secondary),
    ]);
    frame.render_widget(pair(brand, "● LIVE".into(), w), row(top));

    let mut rows = Vec::new();
    let up = format!("Uptime  {}", uptime(m.uptime));
    let host = Line::from(m.host.as_str());
    if host.width() + up.len() + 2 <= w {
        rows.push(pair(
            Line::from(m.host.clone().bold()),
            Span::styled(up, p.secondary).into(),
            w,
        ));
        wrap(&mut rows, &m.os, w, p.secondary);
    } else {
        wrap(&mut rows, &m.host, w, Style::default().bold());
        wrap(&mut rows, &m.os, w, p.secondary);
        rows.push(Line::styled(up, p.secondary));
    }
    rows.push(Line::default());
    let wide = w >= 62;
    let col = if wide { (w - 4) / 2 } else { w };
    let detail = if m.cpu.is_some() {
        format!("{} logical CPUs", m.system.cpus().len())
    } else {
        "Sampling…".into()
    };
    let history_width = col.saturating_sub(detail.len() + 2).min(m.history.len());
    let history_row = rows.len() + 2;
    let cpu = panel("CPU", m.cpu.map(f64::from), detail, col, p);
    let (ram, detail) = usage(m.system.used_memory(), m.system.total_memory());
    let memory = panel("Memory", ram, detail, col, p);
    if wide {
        for (left, right) in cpu.into_iter().zip(memory) {
            let mut line = pair(left, Line::default(), w - col);
            line.spans.extend(right.spans);
            rows.push(line);
        }
    } else {
        rows.extend(cpu);
        rows.push(Line::default());
        rows.extend(memory);
    }
    rows.push(Line::default());
    storage(&mut rows, m, w, p);
    let height = usize::from(area.bottom() - top - 2);
    let spare = height.saturating_sub(rows.len());
    let gap = usize::from(spare > 0);
    if spare >= 3 {
        let rule = Line::styled("─".repeat(w), p.secondary.dim());
        frame.render_widget(rule.clone(), row(top + 1));
        frame.render_widget(rule, row(area.bottom() - 2));
    }
    let limit = rows.len().saturating_sub(height);
    *scroll = (*scroll).min(limit);
    let start = top + 1 + gap as u16 + u16::from(spare >= 4);
    for (i, line) in rows.into_iter().skip(*scroll).take(height).enumerate() {
        frame.render_widget(line, row(start + i as u16));
    }
    if let Some(y) = history_row.checked_sub(*scroll).filter(|&y| y < height) {
        let data = &m.history[m.history.len() - history_width..];
        let spark = Sparkline::default().data(data).max(100).style(p.secondary);
        frame.render_widget(
            spark,
            Rect::new(
                x + (col - history_width) as u16,
                start + y as u16,
                history_width as u16,
                1,
            ),
        );
    }
    let mut keys = vec!["q".bold(), Span::styled(" quit", p.secondary)];
    if limit > 0 {
        keys.extend(["   ↑↓".bold(), Span::styled(" scroll", p.secondary)]);
    }
    let status = if limit > 0 {
        format!("{}/{}", *scroll + 1, limit + 1)
    } else {
        "1s refresh".into()
    };
    frame.render_widget(
        pair(keys.into(), Span::styled(status, p.secondary).into(), w),
        row(area.bottom() - 1),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn formats_boundaries() {
        assert_eq!(uptime(90061), "1d 01:01:01");
        assert_eq!(size(1 << 30), "1.0 GiB");
        assert_eq!(usage(0, 0).0, None);
        let p = Palette::detect();
        assert_eq!(p.level(75.), p.amber);
        assert_eq!(p.level(90.), p.red);
        for n in [0., 50., 100.] {
            assert_eq!(bar(Some(n), 28, p).width(), 28);
        }
    }

    #[test]
    fn responsive_dashboard() {
        let mut m = Metrics::new();
        m.cpu = Some(42.5);
        m.history[59] = 50;
        m.host = "workstation".into();
        m.os = "Example OS".into();
        let mut scroll = 0;
        for (w, h) in [
            (1, 1),
            (29, 3),
            (30, 4),
            (40, 22),
            (65, 22),
            (66, 22),
            (80, 24),
            (140, 32),
        ] {
            let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
            term.draw(|f| draw(f, &m, &mut scroll)).unwrap();
            let lines: Vec<String> = term
                .backend()
                .buffer()
                .content
                .chunks(w as usize)
                .map(|r| r.iter().map(|cell| cell.symbol()).collect())
                .collect();
            if h >= 4 {
                assert!(lines.last().unwrap().contains("quit"));
                if h >= 22 {
                    let cpu = lines.iter().find(|l| l.contains("42.5%")).unwrap();
                    assert_eq!(cpu.contains("Memory"), w >= 66);
                    assert!(lines.iter().any(|l| l.contains("Storage")));
                    assert!(
                        lines
                            .iter()
                            .any(|l| l.contains("logical CPUs") && l.contains('▄'))
                    );
                }
                scroll = usize::MAX;
                term.draw(|f| draw(f, &m, &mut scroll)).unwrap();
                assert!(scroll < usize::MAX);
                scroll = 0;
            }
        }
    }
}
