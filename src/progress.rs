use std::io::{self, Read, Write};
use std::time::{Duration, Instant};

const BAR_WIDTH: usize = 24;
const SPINNER_FRAMES: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}

pub fn render_bar_line(
    arrow: &str,
    label: &str,
    done: u64,
    total: Option<u64>,
    elapsed_s: f64,
) -> String {
    let speed = if elapsed_s > 0.05 {
        format!("{}/s", format_bytes((done as f64 / elapsed_s) as u64))
    } else {
        "...".to_string()
    };

    match total {
        Some(t) if t > 0 => {
            let frac = (done as f64 / t as f64).clamp(0.0, 1.0);
            let filled = (frac * BAR_WIDTH as f64).round() as usize;
            let empty = BAR_WIDTH.saturating_sub(filled);
            let bar = format!("{}{}", "█".repeat(filled), "░".repeat(empty));
            format!(
                "{} {}  [{}] {:>3.0}%  {} / {}  ({})",
                arrow,
                label,
                bar,
                frac * 100.0,
                format_bytes(done),
                format_bytes(t),
                speed
            )
        }
        _ => format!("{} {}  {}  ({})", arrow, label, format_bytes(done), speed),
    }
}

pub struct ProgressBar {
    arrow: String,
    label: String,
    total: Option<u64>,
    done: u64,
    started: Instant,
    last_draw: Instant,
}

impl ProgressBar {
    pub fn new(arrow: &str, label: impl Into<String>, total: Option<u64>) -> Self {
        let now = Instant::now();
        let mut pb = Self {
            arrow: arrow.to_string(),
            label: label.into(),
            total,
            done: 0,
            started: now,
            last_draw: now - Duration::from_secs(1),
        };
        pb.draw(true);
        pb
    }

    pub fn inc(&mut self, n: u64) {
        self.done += n;
        self.draw(false);
    }

    fn draw(&mut self, force: bool) {
        if !force && self.last_draw.elapsed() < Duration::from_millis(60) {
            return;
        }
        self.last_draw = Instant::now();
        let line = render_bar_line(
            &self.arrow,
            &self.label,
            self.done,
            self.total,
            self.started.elapsed().as_secs_f64(),
        );
        print!("\r\x1b[2K{}", line);
        let _ = io::stdout().flush();
    }

    pub fn finish(&self) {
        let line = render_bar_line(
            "✓",
            &self.label,
            self.total.unwrap_or(self.done),
            self.total,
            self.started.elapsed().as_secs_f64(),
        );
        println!("\r\x1b[2K{}", line);
    }
}

/// Wraps any `Read` source (e.g. an upload payload) and updates a `ProgressBar` as chunks are sent.
pub struct ProgressReader<R> {
    inner: R,
    bar: ProgressBar,
}

impl<R: Read> ProgressReader<R> {
    pub fn new(inner: R, arrow: &str, label: impl Into<String>, total: u64) -> Self {
        Self {
            inner,
            bar: ProgressBar::new(arrow, label, Some(total)),
        }
    }

    pub fn finish(self) {
        self.bar.finish();
    }
}

impl<R: Read> Read for ProgressReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        if n > 0 {
            self.bar.inc(n as u64);
        }
        Ok(n)
    }
}

/// Single-line braille spinner for waiting states (e.g. browser login approval).
pub struct Spinner {
    message: String,
    started: Instant,
    tick: usize,
}

impl Spinner {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            started: Instant::now(),
            tick: 0,
        }
    }

    pub fn step(&mut self) {
        let frame = SPINNER_FRAMES[self.tick % SPINNER_FRAMES.len()];
        self.tick = self.tick.wrapping_add(1);
        let secs = self.started.elapsed().as_secs();
        print!("\r\x1b[2K{} {} ({}s)", frame, self.message, secs);
        let _ = io::stdout().flush();
    }

    pub fn finish(&self, final_msg: &str) {
        println!("\r\x1b[2K{}", final_msg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_human_readable_byte_sizes() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2.0 KB");
        assert_eq!(format_bytes(3 * 1024 * 1024), "3.00 MB");
    }

    #[test]
    fn renders_percentage_and_sizes_in_bar() {
        let line = render_bar_line("↓", "jash v0.1.0", 512 * 1024, Some(1024 * 1024), 1.0);
        assert!(line.contains("50%"));
        assert!(line.contains("512.0 KB / 1.00 MB"));
        assert!(line.contains("KB/s"));
    }
}
