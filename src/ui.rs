use crate::metrics::Metrics;
use ratatui::{Frame, layout::Rect, style::Stylize, text::Line};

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

fn meter(rows: &mut Vec<Line<'static>>, width: usize, label: &str, percent: f64, detail: String) {
    let percent = percent.clamp(0.0, 100.0);
    let prefix = format!("{label:<7} {percent:5.1}%");
    let inline = width >= prefix.len() + detail.len() + 14;
    let suffix = if inline {
        format!("  {detail}")
    } else {
        String::new()
    };
    let length = width
        .saturating_sub(prefix.len() + suffix.len() + 2)
        .min(60);
    let filled = (percent * length as f64 / 100.0).round() as usize;
    rows.push(Line::from(vec![
        format!("{prefix}  ").bold(),
        "█".repeat(filled).into(),
        "░".repeat(length - filled).dim(),
        suffix.into(),
    ]));
    if !inline {
        rows.push(Line::from(detail).dim());
    }
}

fn storage(rows: &mut Vec<Line<'static>>, width: usize, label: &str, used: u64, total: u64) {
    if total == 0 {
        rows.push(format!("{label}   unavailable").into());
        return;
    }
    meter(
        rows,
        width,
        label,
        used as f64 * 100.0 / total as f64,
        format!("{} / {}", size(used), size(total)),
    );
}

pub fn draw(frame: &mut Frame, m: &Metrics, scroll: &mut usize) {
    let area = frame.area();
    let pad = if area.width >= 40 { 2 } else { 0 };
    let width = area.width.saturating_sub(2 * pad);
    let w = usize::from(width);
    let system = &m.system;
    let mut rows = vec![
        Line::from(m.host.clone()).bold(),
        Line::from(m.os.clone()),
        Line::from(format!("Uptime  {}", uptime(m.uptime))),
        Line::default(),
    ];
    let threads = format!("{} logical CPUs", system.cpus().len());
    if let Some(cpu) = m.cpu {
        meter(&mut rows, w, "CPU", cpu.into(), threads);
    } else {
        rows.push("CPU     Sampling…".into());
    }
    storage(
        &mut rows,
        w,
        "Memory",
        system.used_memory(),
        system.total_memory(),
    );
    rows.push(Line::default());
    rows.push(Line::from("Disks   used / total").bold());
    if m.disks.list().is_empty() {
        rows.push("No disks detected".into());
    }
    for disk in &m.disks {
        rows.push(disk.mount_point().display().to_string().into());
        let total = disk.total_space();
        storage(
            &mut rows,
            w,
            "Used",
            total.saturating_sub(disk.available_space()),
            total,
        );
    }
    let height = usize::from(area.height.saturating_sub(1));
    let limit = rows.len().saturating_sub(height);
    *scroll = (*scroll).min(limit);
    let header = if limit > 0 {
        " pulse   q quit   ↑↓ scroll "
    } else {
        " pulse   q quit "
    };
    frame.render_widget(Line::from(header).bold().reversed(), area);
    for (i, row) in rows.into_iter().skip(*scroll).take(height).enumerate() {
        frame.render_widget(
            row,
            Rect::new(area.x + pad, area.y + 1 + i as u16, width, 1),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats_boundaries() {
        assert_eq!(uptime(90061), "1d 01:01:01");
        assert_eq!(size(1 << 30), "1.0 GiB");
    }

    #[test]
    fn meters_fit_compact_and_wide_layouts() {
        for width in [24, 40, 80] {
            let mut rows = Vec::new();
            storage(&mut rows, width, "Memory", 512, 1024);
            assert!(rows.iter().all(|row| row.width() <= width));
            assert!(rows[0].to_string().contains("50.0%"));
        }
    }
}
