//! System screen — live system monitor with CPU sparklines and process table.

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};

use ratatui::widgets::{
    Block, Borders, Cell, Gauge, Paragraph, Row, Sparkline, Table, TableState,
};
use ratatui::Frame;

use super::{Action, Screen};

/// Sort mode for the process table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SortMode {
    Cpu,
    Mem,
    Name,
}

impl SortMode {
    fn next(self) -> Self {
        match self {
            SortMode::Cpu => SortMode::Mem,
            SortMode::Mem => SortMode::Name,
            SortMode::Name => SortMode::Cpu,
        }
    }

    fn label(self) -> &'static str {
        match self {
            SortMode::Cpu => "CPU%",
            SortMode::Mem => "MEM",
            SortMode::Name => "NAME",
        }
    }
}

/// Maximum number of sparkline history readings to keep per core.
const SPARKLINE_HISTORY: usize = 60;

/// System screen state.
pub struct SystemScreen {
    /// Latest system snapshot.
    snapshot: Option<fs_system::SystemSnapshot>,
    /// Latest process list.
    processes: Vec<fs_procs::process::ProcessInfo>,
    /// Per-core CPU usage history for sparklines (last 60 readings).
    cpu_history: Vec<Vec<u64>>,
    /// Selected row in the process table.
    proc_selected: usize,
    /// Current sort mode for the process table.
    sort_mode: SortMode,
    /// Tick counter — used to throttle expensive calls to every 4 ticks (1s).
    tick_count: u32,
}

impl SystemScreen {
    /// Create a new system screen with an initial snapshot.
    pub fn new() -> Self {
        let snapshot = fs_system::snapshot().ok();
        let processes = Self::fetch_processes(SortMode::Cpu);

        // Initialize per-core history from the initial snapshot.
        let cpu_history = if let Some(ref snap) = snapshot {
            snap.cpu
                .cores
                .iter()
                .map(|core| vec![core.usage as u64])
                .collect()
        } else {
            Vec::new()
        };

        Self {
            snapshot,
            processes,
            cpu_history,
            proc_selected: 0,
            sort_mode: SortMode::Cpu,
            tick_count: 0,
        }
    }

    /// Fetch and sort processes according to the current sort mode.
    fn fetch_processes(sort_mode: SortMode) -> Vec<fs_procs::process::ProcessInfo> {
        let sort_field = match sort_mode {
            SortMode::Cpu => fs_procs::filter::SortField::Cpu,
            SortMode::Mem => fs_procs::filter::SortField::Mem,
            SortMode::Name => fs_procs::filter::SortField::Name,
        };
        let opts = fs_procs::ListOptions {
            sort: sort_field,
            ..Default::default()
        };
        fs_procs::list(&opts).unwrap_or_default()
    }

    /// Refresh system data and push CPU readings to sparkline history.
    fn refresh(&mut self) {
        if let Ok(snap) = fs_system::snapshot() {
            // Update per-core sparkline history.
            // Ensure cpu_history has the right number of entries.
            let core_count = snap.cpu.cores.len();
            self.cpu_history.resize_with(core_count, Vec::new);

            for (i, core) in snap.cpu.cores.iter().enumerate() {
                let history = &mut self.cpu_history[i];
                history.push(core.usage as u64);
                if history.len() > SPARKLINE_HISTORY {
                    history.remove(0);
                }
            }

            self.snapshot = Some(snap);
        }

        self.processes = Self::fetch_processes(self.sort_mode);

        // Clamp selection to valid range.
        if !self.processes.is_empty() {
            self.proc_selected = self.proc_selected.min(self.processes.len() - 1);
        } else {
            self.proc_selected = 0;
        }
    }

    /// Re-sort the current process list in place (without re-fetching).
    fn resort_processes(&mut self) {
        match self.sort_mode {
            SortMode::Cpu => self.processes.sort_by(|a, b| {
                b.cpu_percent
                    .partial_cmp(&a.cpu_percent)
                    .unwrap_or(std::cmp::Ordering::Equal)
            }),
            SortMode::Mem => self
                .processes
                .sort_by(|a, b| b.memory_bytes.cmp(&a.memory_bytes)),
            SortMode::Name => self
                .processes
                .sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
        }
    }
}

impl Screen for SystemScreen {
    fn handle_key(&mut self, key: KeyEvent) -> Option<Action> {
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                if self.proc_selected < self.processes.len().saturating_sub(1) {
                    self.proc_selected += 1;
                }
                Some(Action::None)
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.proc_selected = self.proc_selected.saturating_sub(1);
                Some(Action::None)
            }
            KeyCode::Char('s') => {
                self.sort_mode = self.sort_mode.next();
                self.resort_processes();
                Some(Action::None)
            }
            _ => None,
        }
    }

    fn tick(&mut self) {
        self.tick_count += 1;
        // Refresh every 4 ticks (1 second) — snapshot() sleeps internally.
        if self.tick_count % 4 == 0 {
            self.refresh();
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect) {
        // Split into top half (CPU/memory) and bottom half (process table).
        let main_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(area);

        self.draw_top(frame, main_chunks[0]);
        self.draw_bottom(frame, main_chunks[1]);
    }
}

impl SystemScreen {
    /// Draw the top half: CPU gauge, per-core sparklines, memory gauge.
    fn draw_top(&self, frame: &mut Frame, area: Rect) {
        if let Some(ref snap) = self.snapshot {
            // Layout: CPU gauge (3), sparklines (flexible), memory gauge (3)
            let core_count = snap.cpu.cores.len();
            // Each sparkline row shows 2 cores side by side, each needing 3 rows.
            let sparkline_rows = ((core_count + 1) / 2) as u16;
            let sparkline_height = (sparkline_rows * 3).min(area.height.saturating_sub(6));

            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),                // Overall CPU gauge
                    Constraint::Length(sparkline_height), // Per-core sparklines
                    Constraint::Length(3),                // Memory gauge
                ])
                .split(area);

            // --- Overall CPU gauge ---
            let cpu_pct = snap.cpu.total_usage as f64;
            let cpu_label = format!(
                "CPU: {:.1}% — {} ({} cores)",
                cpu_pct, snap.cpu.brand, snap.cpu.core_count
            );
            let cpu_gauge = Gauge::default()
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::DarkGray))
                        .title(" CPU "),
                )
                .gauge_style(Style::default().fg(Color::Cyan))
                .ratio((cpu_pct / 100.0).clamp(0.0, 1.0))
                .label(cpu_label);
            frame.render_widget(cpu_gauge, chunks[0]);

            // --- Per-core sparklines ---
            let sparkline_block = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(" Per-Core CPU ");
            let inner = sparkline_block.inner(chunks[1]);
            frame.render_widget(sparkline_block, chunks[1]);

            if inner.height > 0 && !self.cpu_history.is_empty() {
                // Show sparklines in two columns.
                let cols = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                    .split(inner);

                let left_cores = (core_count + 1) / 2;
                let rows_per_col = |count: usize| {
                    let constraints: Vec<Constraint> =
                        (0..count).map(|_| Constraint::Length(2)).collect();
                    constraints
                };

                // Left column
                let left_areas =
                    Layout::default()
                        .direction(Direction::Vertical)
                        .constraints(rows_per_col(left_cores))
                        .split(cols[0]);

                for i in 0..left_cores.min(left_areas.len()) {
                    if i < self.cpu_history.len() {
                        let label = format!("c{}: {}%", i, snap.cpu.cores.get(i).map_or(0.0, |c| c.usage) as u64);
                        let sparkline = Sparkline::default()
                            .data(&self.cpu_history[i])
                            .max(100)
                            .style(Style::default().fg(Color::Cyan));
                        // Render label + sparkline
                        let sub = Layout::default()
                            .direction(Direction::Horizontal)
                            .constraints([Constraint::Length(12), Constraint::Min(1)])
                            .split(left_areas[i]);
                        let lbl = Paragraph::new(label).style(Style::default().fg(Color::Gray));
                        frame.render_widget(lbl, sub[0]);
                        frame.render_widget(sparkline, sub[1]);
                    }
                }

                // Right column
                let right_count = core_count.saturating_sub(left_cores);
                if right_count > 0 {
                    let right_areas = Layout::default()
                        .direction(Direction::Vertical)
                        .constraints(rows_per_col(right_count))
                        .split(cols[1]);

                    for j in 0..right_count.min(right_areas.len()) {
                        let idx = left_cores + j;
                        if idx < self.cpu_history.len() {
                            let label = format!("c{}: {}%", idx, snap.cpu.cores.get(idx).map_or(0.0, |c| c.usage) as u64);
                            let sparkline = Sparkline::default()
                                .data(&self.cpu_history[idx])
                                .max(100)
                                .style(Style::default().fg(Color::Cyan));
                            let sub = Layout::default()
                                .direction(Direction::Horizontal)
                                .constraints([Constraint::Length(12), Constraint::Min(1)])
                                .split(right_areas[j]);
                            let lbl =
                                Paragraph::new(label).style(Style::default().fg(Color::Gray));
                            frame.render_widget(lbl, sub[0]);
                            frame.render_widget(sparkline, sub[1]);
                        }
                    }
                }
            }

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
                        .border_style(Style::default().fg(Color::DarkGray))
                        .title(" Memory "),
                )
                .gauge_style(Style::default().fg(Color::Green))
                .ratio((mem_pct / 100.0).clamp(0.0, 1.0))
                .label(mem_label);
            frame.render_widget(mem_gauge, chunks[2]);
        } else {
            let msg = Paragraph::new("Loading system info...")
                .block(Block::default().borders(Borders::ALL).title(" System "));
            frame.render_widget(msg, area);
        }
    }

    /// Draw the bottom half: process table.
    fn draw_bottom(&self, frame: &mut Frame, area: Rect) {
        let sort_indicator = format!(" Processes (sort: {}, press s to cycle) ", self.sort_mode.label());

        let header = Row::new(vec![
            Cell::from("PID").style(Style::default().add_modifier(Modifier::BOLD)),
            Cell::from("NAME").style(Style::default().add_modifier(Modifier::BOLD)),
            Cell::from("CPU%").style(Style::default().add_modifier(Modifier::BOLD)),
            Cell::from("MEM").style(Style::default().add_modifier(Modifier::BOLD)),
        ])
        .bottom_margin(1);

        let rows: Vec<Row> = self
            .processes
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let style = if i == self.proc_selected {
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Cyan)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };

                Row::new(vec![
                    Cell::from(p.pid.to_string()),
                    Cell::from(p.name.clone()),
                    Cell::from(format!("{:.1}", p.cpu_percent)),
                    Cell::from(fs_procs::format_memory(p.memory_bytes)),
                ])
                .style(style)
            })
            .collect();

        let widths = [
            Constraint::Length(8),
            Constraint::Min(20),
            Constraint::Length(8),
            Constraint::Length(10),
        ];

        let table = Table::new(rows, widths).header(header).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(sort_indicator),
        );

        // Use TableState for scroll support.
        let mut table_state = TableState::default();
        table_state.select(Some(self.proc_selected));
        frame.render_stateful_widget(table, area, &mut table_state);
    }
}
