use crate::assets::{ProjectWithAssets, format_size};
use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
};
use std::io;
use std::time::{Duration, SystemTime};

fn format_last_modified(last_modified: SystemTime) -> String {
    let now = SystemTime::now();
    let duration = now.duration_since(last_modified).unwrap_or(Duration::ZERO);

    let days = duration.as_secs() / 86400;
    let hours = (duration.as_secs() % 86400) / 3600;

    if days > 365 {
        let years = days / 365;
        format!("{}y ago", years)
    } else if days > 30 {
        let months = days / 30;
        format!("{}mo ago", months)
    } else if days > 0 {
        format!("{}d ago", days)
    } else if hours > 0 {
        format!("{}h ago", hours)
    } else {
        "recent".to_string()
    }
}

pub struct App {
    pub projects: Vec<ProjectWithAssets>,
    pub selected_project: usize,
    pub selected_asset: usize,
    pub mode: AppMode,
    pub list_state: ListState,
    pub sort_order: SortOrder,
    pub selected_sort_option: usize,
}

#[derive(Debug, PartialEq)]
pub enum AppMode {
    ProjectSelection,
    AssetSelection,
    Confirmation,
    SortMenu,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SortOrder {
    LastModifiedAsc,
    LastModifiedDesc,
    SizeAsc,
    SizeDesc,
}

impl App {
    pub fn new(projects: Vec<ProjectWithAssets>) -> Self {
        let mut app = Self {
            projects,
            selected_project: 0,
            selected_asset: 0,
            mode: AppMode::ProjectSelection,
            list_state: ListState::default(),
            sort_order: SortOrder::LastModifiedAsc,
            selected_sort_option: 0,
        };
        app.apply_sorting();
        app.list_state.select(Some(0));
        app
    }

    pub fn next(&mut self) {
        match self.mode {
            AppMode::ProjectSelection => {
                if !self.projects.is_empty() {
                    self.selected_project = (self.selected_project + 1) % self.projects.len();
                }
            }
            AppMode::AssetSelection => {
                if let Some(project) = self.projects.get(self.selected_project)
                    && !project.assets.is_empty()
                {
                    self.selected_asset = (self.selected_asset + 1) % project.assets.len();
                }
            }
            _ => {}
        }
    }

    pub fn previous(&mut self) {
        match self.mode {
            AppMode::ProjectSelection => {
                if !self.projects.is_empty() {
                    self.selected_project = if self.selected_project == 0 {
                        self.projects.len() - 1
                    } else {
                        self.selected_project - 1
                    };
                }
            }
            AppMode::AssetSelection => {
                if let Some(project) = self.projects.get(self.selected_project)
                    && !project.assets.is_empty()
                {
                    self.selected_asset = if self.selected_asset == 0 {
                        project.assets.len() - 1
                    } else {
                        self.selected_asset - 1
                    };
                }
            }
            _ => {}
        }
    }

    pub fn toggle_asset(&mut self) {
        if let Some(project) = self.projects.get_mut(self.selected_project)
            && let Some(asset) = project.assets.get_mut(self.selected_asset)
        {
            asset.selected = !asset.selected;
        }
    }

    pub fn toggle_project(&mut self) {
        if let Some(project) = self.projects.get_mut(self.selected_project) {
            project.toggle_selection();
        }
    }

    pub fn select_all_assets(&mut self) {
        if let Some(project) = self.projects.get_mut(self.selected_project) {
            project.select_all_assets();
        }
    }

    pub fn deselect_all_assets(&mut self) {
        if let Some(project) = self.projects.get_mut(self.selected_project) {
            project.deselect_all_assets();
        }
    }

    pub fn has_selected_assets(&self) -> bool {
        self.projects
            .get(self.selected_project)
            .map(|p| p.assets.iter().any(|a| a.selected))
            .unwrap_or(false)
    }

    pub fn has_selected_projects(&self) -> bool {
        self.projects.iter().any(|p| p.selected)
    }

    pub fn get_selected_assets(&self) -> Vec<(String, Vec<String>)> {
        let mut result = Vec::new();

        for project_with_assets in &self.projects {
            // Only include assets from selected projects, and auto-select all assets for those projects
            if project_with_assets.selected {
                let selected_assets: Vec<String> = project_with_assets
                    .assets
                    .iter()
                    .map(|a| a.path.clone())
                    .collect();

                if !selected_assets.is_empty() {
                    result.push((project_with_assets.project.path.clone(), selected_assets));
                }
            }
        }

        result
    }

    pub fn apply_sorting(&mut self) {
        match self.sort_order {
            SortOrder::LastModifiedAsc => {
                self.projects
                    .sort_by(|a, b| a.project.last_modified.cmp(&b.project.last_modified));
            }
            SortOrder::LastModifiedDesc => {
                self.projects
                    .sort_by(|a, b| b.project.last_modified.cmp(&a.project.last_modified));
            }
            SortOrder::SizeAsc => {
                self.projects
                    .sort_by(|a, b| a.total_size.cmp(&b.total_size));
            }
            SortOrder::SizeDesc => {
                self.projects
                    .sort_by(|a, b| b.total_size.cmp(&a.total_size));
            }
        }
        self.selected_project = 0;
    }
}

pub fn run_ui(projects: Vec<ProjectWithAssets>) -> Result<Vec<(String, Vec<String>)>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(projects);

    loop {
        terminal.draw(|f| ui(f, &mut app))?;

        if let Event::Key(key) = event::read()? {
            match app.mode {
                AppMode::ProjectSelection => match key.code {
                    KeyCode::Up | KeyCode::Char('k') => app.previous(),
                    KeyCode::Down | KeyCode::Char('j') => app.next(),
                    KeyCode::Char(' ') | KeyCode::Enter => app.toggle_project(),
                    KeyCode::Char('c') => {
                        if app.has_selected_projects() {
                            app.mode = AppMode::Confirmation;
                        }
                    }
                    KeyCode::Char('s') => {
                        app.mode = AppMode::SortMenu;
                        app.selected_sort_option = match app.sort_order {
                            SortOrder::LastModifiedAsc => 0,
                            SortOrder::LastModifiedDesc => 1,
                            SortOrder::SizeAsc => 2,
                            SortOrder::SizeDesc => 3,
                        };
                    }
                    KeyCode::Char('q') => break,
                    _ => {}
                },
                AppMode::AssetSelection => match key.code {
                    KeyCode::Up | KeyCode::Char('k') => app.previous(),
                    KeyCode::Down | KeyCode::Char('j') => app.next(),
                    KeyCode::Char(' ') => app.toggle_asset(),
                    KeyCode::Char('a') => app.select_all_assets(),
                    KeyCode::Char('d') => app.deselect_all_assets(),
                    KeyCode::Enter => {
                        if app.has_selected_assets() {
                            app.mode = AppMode::Confirmation;
                        }
                    }
                    KeyCode::Esc => app.mode = AppMode::ProjectSelection,
                    KeyCode::Char('q') => break,
                    _ => {}
                },
                AppMode::Confirmation => match key.code {
                    KeyCode::Char('y') | KeyCode::Char('Y') => {
                        let result = app.get_selected_assets();
                        disable_raw_mode()?;
                        execute!(
                            terminal.backend_mut(),
                            LeaveAlternateScreen,
                            DisableMouseCapture
                        )?;
                        terminal.show_cursor()?;
                        return Ok(result);
                    }
                    KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                        app.mode = AppMode::AssetSelection;
                    }
                    _ => {}
                },
                AppMode::SortMenu => match key.code {
                    KeyCode::Up | KeyCode::Char('k') => {
                        app.selected_sort_option = if app.selected_sort_option == 0 {
                            3
                        } else {
                            app.selected_sort_option - 1
                        };
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        app.selected_sort_option = (app.selected_sort_option + 1) % 4;
                    }
                    KeyCode::Enter => {
                        app.sort_order = match app.selected_sort_option {
                            0 => SortOrder::LastModifiedAsc,
                            1 => SortOrder::LastModifiedDesc,
                            2 => SortOrder::SizeAsc,
                            3 => SortOrder::SizeDesc,
                            _ => app.sort_order.clone(),
                        };
                        app.apply_sorting();
                        app.mode = AppMode::ProjectSelection;
                    }
                    KeyCode::Esc => app.mode = AppMode::ProjectSelection,
                    KeyCode::Char('q') => break,
                    _ => {}
                },
            }
        }
    }

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    Ok(Vec::new())
}

fn ui(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(f.size());

    let title = Paragraph::new("Projects Cleaner")
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    match app.mode {
        AppMode::ProjectSelection => render_project_selection(f, app, chunks[1]),
        AppMode::AssetSelection => render_asset_selection(f, app, chunks[1]),
        AppMode::Confirmation => render_confirmation(f, app, chunks[1]),
        AppMode::SortMenu => render_sort_menu(f, app, chunks[1]),
    }

    render_help(f, app, chunks[2]);
}

fn render_project_selection(f: &mut Frame, app: &mut App, area: Rect) {
    let items: Vec<ListItem> = app
        .projects
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let style = if i == app.selected_project {
                Style::default().fg(Color::Black).bg(Color::Cyan)
            } else {
                Style::default()
            };

            let checkbox = if p.selected { "☑" } else { "☐" };
            let checkbox_style = if p.selected {
                Style::default().fg(Color::Green)
            } else {
                Style::default()
            };

            let content = vec![
                Span::styled(
                    format!(
                        "{} ",
                        match i == app.selected_project {
                            true => "▶",
                            false => " ",
                        }
                    ),
                    Style::default().fg(Color::Yellow),
                ),
                Span::styled(format!(" {} ", checkbox), checkbox_style),
                Span::styled(&p.project.name, style),
                Span::raw(" ("),
                Span::styled(
                    match p.project.project_type {
                        crate::project::ProjectType::Rust => "Rust",
                        crate::project::ProjectType::NodeJs => "Node.js",
                        crate::project::ProjectType::Unknown => "Unknown",
                    },
                    Style::default().fg(Color::Magenta),
                ),
                Span::raw(") - "),
                Span::styled(format_size(p.total_size), Style::default().fg(Color::Green)),
                Span::raw(" - "),
                Span::styled(
                    format_last_modified(p.project.last_modified),
                    Style::default().fg(Color::Yellow),
                ),
            ];

            ListItem::new(Line::from(content))
        })
        .collect();

    let list = List::new(items).block(Block::default().borders(Borders::ALL).title("Projects"));

    f.render_stateful_widget(list, area, &mut app.list_state);
}

fn render_asset_selection(f: &mut Frame, app: &mut App, area: Rect) {
    if let Some(project) = app.projects.get(app.selected_project) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(0),
                Constraint::Length(3),
            ])
            .split(area);

        let project_info = Paragraph::new(format!(
            "Project: {} ({})",
            project.project.name,
            match project.project.project_type {
                crate::project::ProjectType::Rust => "Rust",
                crate::project::ProjectType::NodeJs => "Node.js",
                crate::project::ProjectType::Unknown => "Unknown",
            }
        ))
        .style(Style::default().fg(Color::Cyan))
        .block(Block::default().borders(Borders::ALL));
        f.render_widget(project_info, chunks[0]);

        let items: Vec<ListItem> = project
            .assets
            .iter()
            .enumerate()
            .map(|(i, asset)| {
                let style = if i == app.selected_asset {
                    Style::default().bg(Color::DarkGray)
                } else {
                    Style::default()
                };

                let checkbox = if asset.selected { "☑" } else { "☐" };
                let checkbox_style = if asset.selected {
                    Style::default().fg(Color::Green)
                } else {
                    Style::default()
                };

                let content = vec![
                    Span::styled(format!(" {} ", checkbox), checkbox_style),
                    Span::styled(&asset.name, style),
                    Span::raw(" - "),
                    Span::styled(
                        format_size(asset.size_bytes),
                        Style::default().fg(Color::Yellow),
                    ),
                ];

                ListItem::new(Line::from(content))
            })
            .collect();

        let list = List::new(items).block(Block::default().borders(Borders::ALL).title("Assets"));

        let mut list_state = ListState::default();
        list_state.select(Some(app.selected_asset));
        f.render_stateful_widget(list, chunks[1], &mut list_state);

        // Summary
        let selected_size = project.get_selected_size();
        let summary = Paragraph::new(format!(
            "Selected: {} / {}",
            format_size(selected_size),
            format_size(project.total_size)
        ))
        .style(Style::default().fg(Color::Green))
        .block(Block::default().borders(Borders::ALL));
        f.render_widget(summary, chunks[2]);
    }
}

fn render_confirmation(f: &mut Frame, app: &mut App, area: Rect) {
    let selected_projects: Vec<_> = app.projects.iter().filter(|p| p.selected).collect();

    let mut text = vec![
        Line::from(
            "Are you sure you want to delete the build assets of these projects?".to_string(),
        ),
        Line::from(""),
    ];

    let mut total_size = 0u64;

    for project in &selected_projects {
        text.push(Line::from(vec![
            Span::styled("• ", Style::default().fg(Color::Cyan)),
            Span::styled(&project.project.name, Style::default().fg(Color::Cyan)),
            Span::raw(" ("),
            Span::styled(
                match project.project.project_type {
                    crate::project::ProjectType::Rust => "Rust",
                    crate::project::ProjectType::NodeJs => "Node.js",
                    crate::project::ProjectType::Unknown => "Unknown",
                },
                Style::default().fg(Color::Magenta),
            ),
            Span::raw(") - "),
            Span::styled(
                format_size(project.total_size),
                Style::default().fg(Color::Green),
            ),
        ]));

        for asset in &project.assets {
            text.push(Line::from(vec![
                Span::styled("  - ", Style::default().fg(Color::DarkGray)),
                Span::styled(&asset.name, Style::default().fg(Color::Red)),
                Span::raw(" - "),
                Span::styled(
                    format_size(asset.size_bytes),
                    Style::default().fg(Color::Yellow),
                ),
            ]));
        }

        total_size += project.total_size;
        text.push(Line::from(""));
    }

    text.push(Line::from(vec![
        Span::raw("Total space to be freed: "),
        Span::styled(
            format_size(total_size),
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ),
    ]));

    text.push(Line::from(""));
    text.push(Line::from("Are you sure? (y/N)".to_string()));

    let paragraph = Paragraph::new(text).wrap(Wrap { trim: true }).block(
        Block::default()
            .borders(Borders::ALL)
            .title("Confirm Cleanup"),
    );

    f.render_widget(paragraph, area);
}

fn render_sort_menu(f: &mut Frame, app: &mut App, area: Rect) {
    let sort_options = [
        "Last Modified (Oldest First)",
        "Last Modified (Newest First)",
        "Size (Smallest First)",
        "Size (Largest First)",
    ];

    let items: Vec<ListItem> = sort_options
        .iter()
        .enumerate()
        .map(|(i, option)| {
            let style = if i == app.selected_sort_option {
                Style::default().fg(Color::Black).bg(Color::Cyan)
            } else {
                Style::default()
            };

            let marker = if i == app.selected_sort_option {
                "▶ "
            } else {
                "  "
            };
            let current = match (i, app.sort_order.clone()) {
                (0, SortOrder::LastModifiedAsc) => " ✓",
                (1, SortOrder::LastModifiedDesc) => " ✓",
                (2, SortOrder::SizeAsc) => " ✓",
                (3, SortOrder::SizeDesc) => " ✓",
                _ => "",
            };

            let content = vec![
                Span::styled(marker, Style::default().fg(Color::Yellow)),
                Span::styled(*option, style),
                Span::styled(current, Style::default().fg(Color::Green)),
            ];

            ListItem::new(Line::from(content))
        })
        .collect();

    let list = List::new(items).block(Block::default().borders(Borders::ALL).title("Sort By"));

    let mut list_state = ListState::default();
    list_state.select(Some(app.selected_sort_option));
    f.render_stateful_widget(list, area, &mut list_state);
}

fn render_help(f: &mut Frame, app: &App, area: Rect) {
    let help_text = match app.mode {
        AppMode::ProjectSelection => {
            "↑/k ↓/j - Navigate | Space/Enter - Toggle Project | c - Confirm | s - Sort | q - Quit"
        }
        AppMode::AssetSelection => {
            "↑/k ↓/j - Navigate | Space - Toggle | a - All | d - None | Enter - Confirm | Esc - Back | q - Quit"
        }
        AppMode::Confirmation => "y - Yes | n/ESC - No",
        AppMode::SortMenu => "↑/k ↓/j - Navigate | Enter - Select | Esc - Back | q - Quit",
    };

    let help = Paragraph::new(help_text)
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(help, area);
}
