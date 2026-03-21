//! Dashboard screen — system overview with live-updating stats.

use crossterm::event::KeyEvent;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Gauge, Paragraph, Row, Table};
use ratatui::Frame;

use super::{Action, Screen};

/// Dashboard screen state.
pub struct DashboardScreen {
    snapshot: Option<fs_system::SystemSnapshot>,
    disks: Vec<fs_disks::MountInfo>,
    tick_count: u32,
}

impl DashboardScreen {
    /// Create a new dashboard, taking an initial system snapshot.
    pub fn new() -> Self {
        let snapshot = fs_system::snapshot().ok();
        let disks = fs_disks::mounts().unwrap_or_default();
        Self {
            snapshot,
            disks,
            tick_count: 0,
        }
    }

    /// Refresh system data.
    fn refresh(&mut self) {
        if let Ok(snap) = fs_system::snapshot() {
            self.snapshot = Some(snap);
        }
        if let Ok(disks) = fs_disks::mounts() {
            self.disks = disks;
        }
    }
}

impl Screen for DashboardScreen {
    fn handle_key(&mut self, _key: KeyEvent) -> Option<Action> {
        // Dashboard has no special keybinds; everything is global.
        None
    }

    fn tick(&mut self) {
        self.tick_count += 1;
        // Refresh every 4 ticks (1 second).
        if self.tick_count % 4 == 0 {
            self.refresh();
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(5), // system info
                Constraint::Length(3), // CPU gauge
                Constraint::Length(3), // memory gauge
                Constraint::Min(5),   // disk table
            ])
            .split(area);

        // --- System info block ---
        if let Some(ref snap) = self.snapshot {
            let info_lines = vec![
                Line::from(vec![
                    Span::styled("Host: ", Style::default().add_modifier(Modifier::BOLD)),
                    Span::raw(&snap.hostname),
                    Span::raw("  "),
                    Span::styled("OS: ", Style::default().add_modifier(Modifier::BOLD)),
                    Span::raw(&snap.os),
                ]),
                Line::from(vec![
                    Span::styled("Kernel: ", Style::default().add_modifier(Modifier::BOLD)),
                    Span::raw(&snap.kernel),
                    Span::raw("  "),
                    Span::styled("Uptime: ", Style::default().add_modifier(Modifier::BOLD)),
                    Span::raw(fs_system::format_uptime(snap.uptime)),
                ]),
                Line::from(vec![
                    Span::styled("Load: ", Style::default().add_modifier(Modifier::BOLD)),
                    Span::raw(format!(
                        "{:.2}  {:.2}  {:.2}",
                        snap.load_average.one, snap.load_average.five, snap.load_average.fifteen
                    )),
                ]),
            ];
            let info = Paragraph::new(info_lines).block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Gray))
                    .title(" System "),
            );
            frame.render_widget(info, chunks[0]);

            // --- CPU gauge ---
            let cpu_pct = snap.cpu.total_usage as f64;
            let cpu_label = format!(
                "CPU: {:.1}% — {} ({} cores)",
                cpu_pct, snap.cpu.brand, snap.cpu.core_count
            );
            let cpu_gauge = Gauge::default()
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::Gray))
                        .title(" CPU "),
                )
                .gauge_style(Style::default().fg(Color::Cyan))
                .ratio((cpu_pct / 100.0).clamp(0.0, 1.0))
                .label(cpu_label);
            frame.render_widget(cpu_gauge, chunks[1]);

            // --- Memory gauge ---
            let mem_pct = snap.memory.usage_percent;
            let mem_label = format!(
                "Memory: {:.1}% — {} / {}",
                mem_pct,
                fs_system::format_bytes(snap.memory.used),
                fs_system::format_bytes(snap.memory.total),
            );
            let mem_gauge = Gauge::default()
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::Gray))
                        .title(" Memory "),
                )
                .gauge_style(Style::default().fg(Color::Green))
                .ratio((mem_pct / 100.0).clamp(0.0, 1.0))
                .label(mem_label);
            frame.render_widget(mem_gauge, chunks[2]);
        } else {
            let msg = Paragraph::new("Loading system info...")
                .style(Style::default().fg(Color::White))
                .block(Block::default().borders(Borders::ALL).title(" System ")
                    .border_style(Style::default().fg(Color::White)));
            frame.render_widget(msg, chunks[0]);
        }

        // --- Disk table ---
        let header = Row::new(vec!["Mount", "Filesystem", "Total", "Used", "Avail", "Use%"])
            .style(Style::default().add_modifier(Modifier::BOLD))
            .bottom_margin(1);

        let rows: Vec<Row> = self
            .disks
            .iter()
            .map(|d| {
                let pct_style = if d.use_percent > 90.0 {
                    Style::default().fg(Color::Red)
                } else if d.use_percent > 70.0 {
                    Style::default().fg(Color::Yellow)
                } else {
                    Style::default()
                };
                Row::new(vec![
                    d.mount_point.clone(),
                    d.fs_type.clone(),
                    fs_system::format_bytes(d.total_bytes),
                    fs_system::format_bytes(d.used_bytes),
                    fs_system::format_bytes(d.available_bytes),
                    format!("{:.1}%", d.use_percent),
                ])
                .style(pct_style)
            })
            .collect();

        let widths = [
            Constraint::Min(12),
            Constraint::Length(8),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(6),
        ];

        let table = Table::new(rows, widths).header(header).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Gray))
                .title(" Disks "),
        );
        frame.render_widget(table, chunks[3]);
    }
}
