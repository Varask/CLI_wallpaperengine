use crate::apply;
use crate::monitors::Monitor;
use crate::state::{self, ScreenConfig, State};
use crate::wallpapers::{self, Wallpaper};
use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, List, ListItem, ListState, Paragraph,
        canvas::{Canvas, Rectangle},
    },
};
use std::io;

// ─── Form data ───────────────────────────────────────────────────────────────

const SCALING_OPTS: &[&str] = &["default", "stretch", "fit", "fill"];
const CLAMPING_OPTS: &[&str] = &["default", "clamp", "border", "repeat"];

// Field indices — kept in sync with EditForm::new()
const F_WALLPAPER: usize = 0;
const F_FPS: usize = 1;
const F_SILENT: usize = 2;
const F_VOLUME: usize = 3;
const F_SCALING: usize = 4;
const F_CLAMPING: usize = 5;
const F_NO_MOUSE: usize = 6;
const F_NO_PARALLAX: usize = 7;
const F_NO_FULLSCR: usize = 8;
const F_NO_AUDIO: usize = 9;
const F_NO_AUTOMUTE: usize = 10;

enum FieldValue {
    Text(String),
    OptNum(String),
    Bool(bool),
    Cycle { idx: usize, opts: &'static [&'static str] },
}

struct FormField {
    label: &'static str,
    value: FieldValue,
}

struct EditForm {
    fields: Vec<FormField>,
    cursor: usize,
    typing: bool,
}

impl EditForm {
    fn from_config(cfg: Option<&ScreenConfig>) -> Self {
        let c = cfg.cloned().unwrap_or_default();
        let scaling_idx = SCALING_OPTS
            .iter()
            .position(|&s| Some(s) == c.scaling.as_deref())
            .unwrap_or(0);
        let clamping_idx = CLAMPING_OPTS
            .iter()
            .position(|&s| Some(s) == c.clamping.as_deref())
            .unwrap_or(0);

        EditForm {
            fields: vec![
                FormField { label: "Wallpaper",       value: FieldValue::Text(c.wallpaper) },
                FormField { label: "FPS",             value: FieldValue::OptNum(c.fps.map(|v| v.to_string()).unwrap_or_default()) },
                FormField { label: "Silent",          value: FieldValue::Bool(c.silent) },
                FormField { label: "Volume",          value: FieldValue::OptNum(c.volume.map(|v| v.to_string()).unwrap_or_default()) },
                FormField { label: "Scaling",         value: FieldValue::Cycle { idx: scaling_idx,  opts: SCALING_OPTS } },
                FormField { label: "Clamping",        value: FieldValue::Cycle { idx: clamping_idx, opts: CLAMPING_OPTS } },
                FormField { label: "Disable mouse",   value: FieldValue::Bool(c.no_mouse) },
                FormField { label: "Disable parallax",value: FieldValue::Bool(c.no_parallax) },
                FormField { label: "No fullscr pause",value: FieldValue::Bool(c.no_fullscreen_pause) },
                FormField { label: "No audio proc",   value: FieldValue::Bool(c.no_audio_processing) },
                FormField { label: "No automute",     value: FieldValue::Bool(c.no_automute) },
            ],
            cursor: 0,
            typing: false,
        }
    }

    fn to_config(&self) -> Result<ScreenConfig> {
        let wallpaper = match &self.fields[F_WALLPAPER].value {
            FieldValue::Text(s) if s.is_empty() => anyhow::bail!("Wallpaper cannot be empty"),
            FieldValue::Text(s) => s.clone(),
            _ => unreachable!(),
        };
        Ok(ScreenConfig {
            wallpaper,
            fps: self.parse_opt_num(F_FPS, "FPS")?,
            silent: self.get_bool(F_SILENT),
            volume: self.parse_opt_num(F_VOLUME, "Volume")?,
            scaling: self.get_cycle_opt(F_SCALING),
            clamping: self.get_cycle_opt(F_CLAMPING),
            no_mouse: self.get_bool(F_NO_MOUSE),
            no_parallax: self.get_bool(F_NO_PARALLAX),
            no_fullscreen_pause: self.get_bool(F_NO_FULLSCR),
            no_audio_processing: self.get_bool(F_NO_AUDIO),
            no_automute: self.get_bool(F_NO_AUTOMUTE),
        })
    }

    fn parse_opt_num(&self, idx: usize, name: &str) -> Result<Option<u32>> {
        match &self.fields[idx].value {
            FieldValue::OptNum(s) if s.is_empty() => Ok(None),
            FieldValue::OptNum(s) => s
                .parse::<u32>()
                .map(Some)
                .map_err(|_| anyhow::anyhow!("{name} must be a whole number")),
            _ => Ok(None),
        }
    }

    fn get_bool(&self, idx: usize) -> bool {
        matches!(&self.fields[idx].value, FieldValue::Bool(true))
    }

    fn get_cycle_opt(&self, idx: usize) -> Option<String> {
        match &self.fields[idx].value {
            FieldValue::Cycle { idx: i, opts } if *i > 0 => Some(opts[*i].to_string()),
            _ => None,
        }
    }

    fn handle_key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        if self.typing {
            match code {
                KeyCode::Esc | KeyCode::Enter => self.typing = false,
                KeyCode::Char(c) => {
                    // Block non-digit input for numeric fields
                    let is_num = matches!(self.cursor, F_FPS | F_VOLUME);
                    if !is_num || c.is_ascii_digit() {
                        if let FieldValue::Text(s) | FieldValue::OptNum(s) =
                            &mut self.fields[self.cursor].value
                        {
                            s.push(c);
                        }
                    }
                }
                KeyCode::Backspace => {
                    if let FieldValue::Text(s) | FieldValue::OptNum(s) =
                        &mut self.fields[self.cursor].value
                    {
                        s.pop();
                    }
                }
                _ => {}
            }
            return;
        }

        match code {
            KeyCode::Down | KeyCode::Char('j') => {
                if self.cursor + 1 < self.fields.len() {
                    self.cursor += 1;
                }
            }
            KeyCode::Tab => {
                if modifiers.contains(KeyModifiers::SHIFT) {
                    self.cursor = self.cursor.saturating_sub(1);
                } else if self.cursor + 1 < self.fields.len() {
                    self.cursor += 1;
                }
            }
            KeyCode::Up | KeyCode::Char('k') | KeyCode::BackTab => {
                self.cursor = self.cursor.saturating_sub(1);
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                let is_text = matches!(
                    self.fields[self.cursor].value,
                    FieldValue::Text(_) | FieldValue::OptNum(_)
                );
                if is_text {
                    self.typing = true;
                } else {
                    match &mut self.fields[self.cursor].value {
                        FieldValue::Bool(b) => *b = !*b,
                        FieldValue::Cycle { idx, opts } => *idx = (*idx + 1) % opts.len(),
                        _ => {}
                    }
                }
            }
            KeyCode::Left => {
                if let FieldValue::Cycle { idx, opts } = &mut self.fields[self.cursor].value {
                    *idx = if *idx == 0 { opts.len() - 1 } else { *idx - 1 };
                }
            }
            KeyCode::Right => {
                if let FieldValue::Cycle { idx, opts } = &mut self.fields[self.cursor].value {
                    *idx = (*idx + 1) % opts.len();
                }
            }
            _ => {}
        }
    }
}

// ─── Wallpaper picker ────────────────────────────────────────────────────────

struct WallpaperPicker {
    wallpapers: Vec<Wallpaper>,
    filtered: Vec<usize>, // indices into wallpapers
    list_state: ListState,
    query: String,
}

impl WallpaperPicker {
    fn new() -> Self {
        let wallpapers = wallpapers::list();
        let filtered = (0..wallpapers.len()).collect();
        let mut list_state = ListState::default();
        if !wallpapers.is_empty() {
            list_state.select(Some(0));
        }
        WallpaperPicker { wallpapers, filtered, list_state, query: String::new() }
    }

    fn update_filter(&mut self) {
        let q = self.query.to_lowercase();
        self.filtered = self.wallpapers
            .iter()
            .enumerate()
            .filter(|(_, w)| {
                w.id.contains(&q)
                    || w.title.to_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect();
        let sel = if self.filtered.is_empty() { None } else { Some(0) };
        self.list_state.select(sel);
    }

    fn selected_id(&self) -> Option<&str> {
        let i = self.list_state.selected()?;
        let wi = *self.filtered.get(i)?;
        Some(&self.wallpapers[wi].id)
    }

    fn move_up(&mut self) {
        if let Some(i) = self.list_state.selected() {
            if i > 0 {
                self.list_state.select(Some(i - 1));
            }
        }
    }

    fn move_down(&mut self) {
        if let Some(i) = self.list_state.selected() {
            if i + 1 < self.filtered.len() {
                self.list_state.select(Some(i + 1));
            }
        }
    }
}

// ─── App ─────────────────────────────────────────────────────────────────────

enum Mode {
    View,
    Edit,
    Picker,
}

struct App<'a> {
    monitors: &'a [Monitor],
    state: State,
    monitor_idx: usize,
    mode: Mode,
    form: EditForm,
    status: Option<(String, bool)>, // (message, is_ok)
    picker: WallpaperPicker,
}

impl<'a> App<'a> {
    fn new(monitors: &'a [Monitor], state: State) -> Self {
        let monitor_idx = monitors.iter().position(|m| m.focused).unwrap_or(0);
        let form = EditForm::from_config(
            monitors.get(monitor_idx).and_then(|m| state.get(&m.name)),
        );
        App { monitors, state, monitor_idx, mode: Mode::View, form, status: None, picker: WallpaperPicker::new() }
    }

    fn enter_edit(&mut self) {
        self.form = EditForm::from_config(
            self.monitors
                .get(self.monitor_idx)
                .and_then(|m| self.state.get(&m.name)),
        );
        self.status = None;
        self.mode = Mode::Edit;
    }

    fn exit_edit(&mut self) {
        self.mode = Mode::View;
        self.status = None;
    }

    fn enter_picker(&mut self) {
        self.picker = WallpaperPicker::new();
        // Pre-fill search with current wallpaper value
        if let FieldValue::Text(s) = &self.form.fields[F_WALLPAPER].value {
            self.picker.query = s.clone();
            self.picker.update_filter();
        }
        self.mode = Mode::Picker;
    }

    fn confirm_picker(&mut self) {
        if let Some(id) = self.picker.selected_id() {
            let id = id.to_string();
            if let FieldValue::Text(s) = &mut self.form.fields[F_WALLPAPER].value {
                *s = id;
            }
        }
        self.mode = Mode::Edit;
    }

    fn select_monitor(&mut self, idx: usize) {
        self.monitor_idx = idx;
        self.exit_edit();
    }

    fn apply(&mut self) {
        let cfg = match self.form.to_config() {
            Ok(c) => c,
            Err(e) => {
                self.status = Some((e.to_string(), false));
                return;
            }
        };
        let Some(monitor) = self.monitors.get(self.monitor_idx) else { return };
        let screen = monitor.name.clone();

        if let Err(e) = apply::spawn_for_screen(&screen, &cfg) {
            self.status = Some((e.to_string(), false));
            return;
        }
        self.state.insert(screen, cfg);
        if let Err(e) = state::save(&self.state) {
            self.status = Some((format!("Applied but failed to save state: {e}"), false));
            return;
        }
        self.status = Some(("Wallpaper applied!".into(), true));
    }
}

// ─── Entry point ─────────────────────────────────────────────────────────────

pub fn run(monitors: &[Monitor], state: State) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(monitors, state);

    loop {
        terminal.draw(|f| draw(f, &app))?;

        let Event::Key(key) = event::read()? else { continue };
        if key.kind != KeyEventKind::Press { continue; }

        match app.mode {
            Mode::View => match key.code {
                KeyCode::Char('q') | KeyCode::Esc => break,
                KeyCode::Left | KeyCode::Char('h') => {
                    let idx = app.monitor_idx.saturating_sub(1);
                    app.select_monitor(idx);
                }
                KeyCode::Right | KeyCode::Char('l') => {
                    let idx = (app.monitor_idx + 1).min(app.monitors.len().saturating_sub(1));
                    app.select_monitor(idx);
                }
                KeyCode::Enter | KeyCode::Char('e') => app.enter_edit(),
                _ => {}
            },
            Mode::Edit => {
                // Open picker on Enter/Space when cursor is on Wallpaper field and not typing
                if app.form.cursor == F_WALLPAPER
                    && !app.form.typing
                    && matches!(key.code, KeyCode::Char('p'))
                {
                    app.enter_picker();
                } else {
                    match key.code {
                        KeyCode::Esc if !app.form.typing => app.exit_edit(),
                        KeyCode::Char('a') if !app.form.typing => app.apply(),
                        _ => app.form.handle_key(key.code, key.modifiers),
                    }
                }
            }
            Mode::Picker => match key.code {
                KeyCode::Esc => app.mode = Mode::Edit,
                KeyCode::Enter => app.confirm_picker(),
                KeyCode::Up | KeyCode::Char('k') => app.picker.move_up(),
                KeyCode::Down | KeyCode::Char('j') => app.picker.move_down(),
                KeyCode::Backspace => {
                    app.picker.query.pop();
                    app.picker.update_filter();
                }
                KeyCode::Char(c) => {
                    app.picker.query.push(c);
                    app.picker.update_filter();
                }
                _ => {}
            },
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

// ─── Drawing ─────────────────────────────────────────────────────────────────

fn draw(f: &mut Frame, app: &App) {
    let vertical =
        Layout::vertical([Constraint::Percentage(55), Constraint::Percentage(45)]).split(f.area());

    draw_map(f, vertical[0], app.monitors, app.monitor_idx, &app.mode);

    match app.mode {
        Mode::View => draw_details(f, vertical[1], app.monitors, &app.state, app.monitor_idx),
        Mode::Edit => {
            if let Some(monitor) = app.monitors.get(app.monitor_idx) {
                draw_edit_form(f, vertical[1], monitor, &app.form, &app.status);
            }
        }
        Mode::Picker => draw_picker(f, vertical[1], &app.picker),
    }
}

// ─── Monitor map ─────────────────────────────────────────────────────────────

fn draw_map(f: &mut Frame, area: Rect, monitors: &[Monitor], selected: usize, mode: &Mode) {
    if monitors.is_empty() {
        f.render_widget(
            Paragraph::new("No monitors detected").block(Block::bordered().title(" Monitors ")),
            area,
        );
        return;
    }

    let hint = match mode {
        Mode::View => " Monitor Layout  ← → select  e edit  q quit ",
        Mode::Edit => " Monitor Layout  Esc to exit edit mode ",
        Mode::Picker => " Monitor Layout  Esc to cancel picker ",
    };

    let max_x = monitors.iter().map(|m| m.x + m.width as i32).max().unwrap_or(1920) as f64;
    let max_y = monitors.iter().map(|m| m.y + m.height as i32).max().unwrap_or(1080) as f64;
    let pad_x = max_x * 0.03;
    let pad_y = max_y * 0.08;

    let canvas = Canvas::default()
        .block(
            Block::bordered()
                .title(hint)
                .title_style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
                .border_style(Style::default().fg(Color::DarkGray)),
        )
        .x_bounds([-pad_x, max_x + pad_x])
        .y_bounds([-pad_y, max_y + pad_y])
        .paint(move |ctx| {
            for (i, monitor) in monitors.iter().enumerate() {
                let is_sel = i == selected;
                let color = if is_sel { Color::Green } else { Color::Blue };
                let rx = monitor.x as f64;
                let ry = max_y - monitor.y as f64 - monitor.height as f64;
                let rw = monitor.width as f64;
                let rh = monitor.height as f64;

                ctx.draw(&Rectangle { x: rx, y: ry, width: rw, height: rh, color });
                ctx.print(rx + rw * 0.08, ry + rh * 0.62, Line::from(Span::styled(
                    monitor.name.clone(),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                )));
                ctx.print(rx + rw * 0.08, ry + rh * 0.38, Line::from(Span::styled(
                    format!("{}x{}", monitor.width, monitor.height),
                    Style::default().fg(Color::Gray),
                )));
                ctx.print(rx + rw * 0.08, ry + rh * 0.20, Line::from(Span::styled(
                    format!("{:.0} Hz", monitor.refresh_rate),
                    Style::default().fg(Color::DarkGray),
                )));
            }
        });

    f.render_widget(canvas, area);
}

// ─── View mode: details ──────────────────────────────────────────────────────

fn draw_details(f: &mut Frame, area: Rect, monitors: &[Monitor], state: &State, selected: usize) {
    let horizontal =
        Layout::horizontal([Constraint::Percentage(45), Constraint::Percentage(55)]).split(area);
    let Some(monitor) = monitors.get(selected) else { return };
    draw_hw_panel(f, horizontal[0], monitor);
    draw_wp_panel(f, horizontal[1], monitor, state);
}

fn draw_hw_panel(f: &mut Frame, area: Rect, monitor: &Monitor) {
    let lines = vec![
        info_line("  Name        ", &monitor.name, Color::White),
        info_line("  Resolution  ", &format!("{}x{}", monitor.width, monitor.height), Color::White),
        info_line("  Refresh     ", &format!("{:.2} Hz", monitor.refresh_rate), Color::White),
        info_line("  Position    ", &format!("({}, {})", monitor.x, monitor.y), Color::White),
        info_line("  Scale       ", &format!("{:.1}x", monitor.scale), Color::White),
        info_line("  Focused     ", if monitor.focused { "yes" } else { "no" },
            if monitor.focused { Color::Green } else { Color::Gray }),
        Line::from(""),
        info_line("  Model       ", monitor.description.split('(').next().unwrap_or("").trim(), Color::DarkGray),
    ];
    f.render_widget(
        Paragraph::new(lines).block(
            Block::bordered()
                .title(format!(" {} ", monitor.name))
                .title_style(Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))
                .border_style(Style::default().fg(Color::Green)),
        ),
        area,
    );
}

fn draw_wp_panel(f: &mut Frame, area: Rect, monitor: &Monitor, state: &State) {
    let config = state.get(&monitor.name);
    let (border_color, lines) = match config {
        Some(cfg) => (Color::Cyan, vec![
            info_line("  Wallpaper      ", &cfg.wallpaper, Color::Cyan),
            info_line("  FPS            ", &cfg.fps.map(|v| v.to_string()).unwrap_or_else(|| "—".into()), Color::White),
            info_line("  Silent         ", yesno(cfg.silent), bool_color(cfg.silent)),
            info_line("  Volume         ", &cfg.volume.map(|v| v.to_string()).unwrap_or_else(|| "—".into()), Color::White),
            info_line("  Scaling        ", cfg.scaling.as_deref().unwrap_or("default"), Color::White),
            info_line("  Clamping       ", cfg.clamping.as_deref().unwrap_or("default"), Color::White),
            info_line("  Mouse          ", if cfg.no_mouse { "disabled" } else { "enabled" }, bool_color(!cfg.no_mouse)),
            info_line("  Parallax       ", if cfg.no_parallax { "disabled" } else { "enabled" }, bool_color(!cfg.no_parallax)),
            info_line("  Fullscr pause  ", if cfg.no_fullscreen_pause { "disabled" } else { "on fullscreen" }, Color::White),
            info_line("  Audio proc     ", if cfg.no_audio_processing { "disabled" } else { "enabled" }, bool_color(!cfg.no_audio_processing)),
            Line::from(""),
            Line::from(Span::styled("  e  to edit", Style::default().fg(Color::DarkGray).add_modifier(Modifier::ITALIC))),
        ]),
        None => (Color::DarkGray, vec![
            Line::from(""),
            Line::from(Span::styled("  No wallpaper configured",
                Style::default().fg(Color::DarkGray).add_modifier(Modifier::ITALIC))),
            Line::from(""),
            Line::from(Span::styled("  Press e to configure",
                Style::default().fg(Color::DarkGray).add_modifier(Modifier::BOLD))),
        ]),
    };
    f.render_widget(
        Paragraph::new(lines).block(
            Block::bordered()
                .title(" Wallpaper Config ")
                .title_style(Style::default().fg(border_color).add_modifier(Modifier::BOLD))
                .border_style(Style::default().fg(border_color)),
        ),
        area,
    );
}

// ─── Edit mode: form ─────────────────────────────────────────────────────────

fn draw_edit_form(
    f: &mut Frame,
    area: Rect,
    monitor: &Monitor,
    form: &EditForm,
    status: &Option<(String, bool)>,
) {
    // Split: left = form fields, right = hints + status
    let horizontal =
        Layout::horizontal([Constraint::Percentage(65), Constraint::Percentage(35)]).split(area);

    draw_form_fields(f, horizontal[0], monitor, form);
    draw_form_hints(f, horizontal[1], monitor, form, status);
}

fn draw_form_fields(f: &mut Frame, area: Rect, monitor: &Monitor, form: &EditForm) {
    let border_color = if form.typing { Color::Cyan } else { Color::Yellow };
    let mut lines: Vec<Line> = vec![Line::from("")];

    for (i, field) in form.fields.iter().enumerate() {
        let is_sel = i == form.cursor;
        let indicator = if is_sel { "▶ " } else { "  " };
        let label = format!("{}{:<20}", indicator, field.label);
        let (val_str, val_color) = field_display(&field.value, is_sel && form.typing);

        let label_style = if is_sel {
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        };

        lines.push(Line::from(vec![
            Span::styled(label, label_style),
            Span::styled(val_str, Style::default().fg(val_color)),
        ]));
    }

    f.render_widget(
        Paragraph::new(lines).block(
            Block::bordered()
                .title(format!(" Edit: {} ", monitor.name))
                .title_style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
                .border_style(Style::default().fg(border_color)),
        ),
        area,
    );
}

fn draw_form_hints(
    f: &mut Frame,
    area: Rect,
    _monitor: &Monitor,
    form: &EditForm,
    status: &Option<(String, bool)>,
) {
    let field = &form.fields[form.cursor];
    let field_hint = match &field.value {
        FieldValue::Text(_) | FieldValue::OptNum(_) => {
            if form.typing { "Enter/Esc  confirm" } else { "Enter      edit" }
        }
        FieldValue::Bool(_)  => "Space/Enter  toggle",
        FieldValue::Cycle { .. } => "← →  cycle options",
    };

    let wallpaper_hint = if form.cursor == F_WALLPAPER && !form.typing {
        Some(hint_line("p", "open picker"))
    } else {
        None
    };

    let mut lines = vec![
        Line::from(""),
        Line::from(Span::styled(" Controls", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))),
        Line::from(""),
        hint_line("↑↓ / k/j", "navigate fields"),
        hint_line("a",        "apply wallpaper"),
        hint_line("Esc",      "cancel / exit"),
    ];
    if let Some(wh) = wallpaper_hint {
        lines.push(wh);
    }
    lines.extend([
        Line::from(""),
        Line::from(Span::styled(" Current field", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from(Span::styled(format!(" {field_hint}"), Style::default().fg(Color::White))),
    ]);

    if let Some((msg, ok)) = status {
        lines.push(Line::from(""));
        lines.push(Line::from(""));
        let icon = if *ok { "✓" } else { "✗" };
        let color = if *ok { Color::Green } else { Color::Red };
        lines.push(Line::from(Span::styled(
            format!(" {icon} {msg}"),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        )));
    }

    f.render_widget(
        Paragraph::new(lines).block(
            Block::bordered()
                .title(" Help ")
                .title_style(Style::default().fg(Color::DarkGray))
                .border_style(Style::default().fg(Color::DarkGray)),
        ),
        area,
    );
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn field_display(value: &FieldValue, typing: bool) -> (String, Color) {
    match value {
        FieldValue::Text(s) => {
            let d = if typing { format!("{s}▌") } else { s.clone() };
            let c = if typing { Color::Cyan } else if s.is_empty() { Color::DarkGray } else { Color::White };
            (d, c)
        }
        FieldValue::OptNum(s) => {
            let d = if s.is_empty() {
                if typing { "▌".into() } else { "—".into() }
            } else {
                if typing { format!("{s}▌") } else { s.clone() }
            };
            let c = if typing { Color::Cyan } else if s.is_empty() { Color::DarkGray } else { Color::White };
            (d, c)
        }
        FieldValue::Bool(b) => (yesno(*b).into(), bool_color(*b)),
        FieldValue::Cycle { idx, opts } => (format!("◀ {} ▶", opts[*idx]), Color::Cyan),
    }
}

fn info_line<'a>(label: &'a str, value: &str, color: Color) -> Line<'a> {
    Line::from(vec![
        Span::styled(label, Style::default().fg(Color::DarkGray)),
        Span::styled(value.to_string(), Style::default().fg(color)),
    ])
}

fn hint_line(key: &str, desc: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!(" {key:<12}"), Style::default().fg(Color::Yellow)),
        Span::styled(desc.to_string(), Style::default().fg(Color::DarkGray)),
    ])
}

fn yesno(b: bool) -> &'static str {
    if b { "yes" } else { "no" }
}

fn bool_color(b: bool) -> Color {
    if b { Color::Green } else { Color::DarkGray }
}

// ─── Picker ──────────────────────────────────────────────────────────────────

fn draw_picker(f: &mut Frame, area: Rect, picker: &WallpaperPicker) {
    let layout = Layout::horizontal([
        Constraint::Percentage(70),
        Constraint::Percentage(30),
    ])
    .split(area);

    // ── List ──
    let items: Vec<ListItem> = picker
        .filtered
        .iter()
        .map(|&wi| {
            let w = &picker.wallpapers[wi];
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!("{:<14}", w.id),
                    Style::default().fg(Color::DarkGray),
                ),
                Span::styled(
                    w.title.clone(),
                    Style::default().fg(Color::White),
                ),
            ]))
        })
        .collect();

    let count = picker.filtered.len();
    let title = format!(" Wallpapers ({count}) ");

    let list = List::new(items)
        .block(
            Block::bordered()
                .title(title)
                .title_style(Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD))
                .border_style(Style::default().fg(Color::Magenta)),
        )
        .highlight_style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::Magenta)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶ ");

    let mut list_state = picker.list_state.clone();
    f.render_stateful_widget(list, layout[0], &mut list_state);

    // ── Help panel ──
    let search_line = Line::from(vec![
        Span::styled(" Search: ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::styled(
            format!("{}▌", picker.query),
            Style::default().fg(Color::White),
        ),
    ]);

    let lines = vec![
        Line::from(""),
        search_line,
        Line::from(""),
        Line::from(Span::styled(
            " Type to filter",
            Style::default().fg(Color::DarkGray),
        )),
        Line::from(""),
        hint_line("↑↓ / k/j", "navigate"),
        hint_line("Enter",    "select"),
        hint_line("Esc",      "cancel"),
    ];

    f.render_widget(
        Paragraph::new(lines).block(
            Block::bordered()
                .title(" Help ")
                .title_style(Style::default().fg(Color::DarkGray))
                .border_style(Style::default().fg(Color::DarkGray)),
        ),
        layout[1],
    );
}
