use crate::config::{
    default_config_path, info_panel_sections, save_shared_config, SharedConfig,
    CATPPUCCIN_MOCHA_COLORS, PROMPT_BORDER_LAYOUTS, PROMPT_BORDER_STYLES,
    WELCOME_ANIMATION_STYLES, WELCOME_BORDER_STYLES,
};
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::backend::Backend;
use ratatui::layout::{Alignment, Constraint, Direction as LayoutDirection, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};
use ratatui::{Frame, Terminal};
use std::cmp::min;
use std::path::{Path, PathBuf};
use std::time::Duration;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

const BOOL_OPTIONS: &[&str] = &["true", "false"];
const HELP_LINE: &str = "↑/↓ move  Tab section  Space/Enter choose  / filter  s save  r reset  q quit";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    PromptBorder,
    WelcomeScreen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Previous,
    Next,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppExit {
    Success,
    Failure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Group {
    PromptBorder,
    WelcomeText,
    WelcomeColors,
    WelcomeLayout,
    WelcomeBehavior,
    WelcomeVisibility,
    WelcomeInfoPanel,
    WelcomeOverrides,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FieldKey {
    PromptStyle,
    PromptLayout,
    PromptLeftGlyphFrameMs,
    PromptLeftGlyphGlyphs,
    WelcomeMainText,
    WelcomeUrl,
    WelcomeAnimationStyle,
    WelcomeAnimationText,
    WelcomeFrameDelayMs,
    WelcomeFgColor,
    WelcomeBgColor,
    WelcomeAccentColor,
    WelcomeUrlColor,
    WelcomeAnimationColor,
    WelcomePaddingTop,
    WelcomePaddingBottom,
    WelcomeBorderStyle,
    WelcomeBgFillChar,
    WelcomeMinTerminalWidth,
    WelcomeOverlayWidth,
    WelcomeCountdown,
    WelcomeDebug,
    WelcomeEnableScrolling,
    WelcomeShowBanner,
    WelcomeShowMainText,
    WelcomeShowUrl,
    WelcomeShowCountdown,
    WelcomeShowPadding,
    WelcomeShowBorder,
    WelcomeShowInfoPanel,
    WelcomeShowVersion,
    WelcomeShowModel,
    WelcomeShowTips,
    WelcomeShowLoaded,
    WelcomeShowResources,
    WelcomeShowSessions,
    WelcomeModelName,
    WelcomeProviderName,
    WelcomeLogoChar,
    WelcomeBannerFile,
}

#[derive(Debug, Clone, Copy)]
enum FieldKind {
    Picker(&'static [&'static str]),
    Number { step: i64, min: i64, max: i64 },
    Text,
}

#[derive(Debug, Clone, Copy)]
struct FieldSpec {
    key: FieldKey,
    label: &'static str,
    section: Section,
    group: Group,
    kind: FieldKind,
}

const PROMPT_FIELDS: [FieldSpec; 4] = [
    FieldSpec {
        key: FieldKey::PromptStyle,
        label: "style",
        section: Section::PromptBorder,
        group: Group::PromptBorder,
        kind: FieldKind::Picker(PROMPT_BORDER_STYLES),
    },
    FieldSpec {
        key: FieldKey::PromptLayout,
        label: "layout",
        section: Section::PromptBorder,
        group: Group::PromptBorder,
        kind: FieldKind::Picker(PROMPT_BORDER_LAYOUTS),
    },
    FieldSpec {
        key: FieldKey::PromptLeftGlyphFrameMs,
        label: "leftGlyph.frameMs",
        section: Section::PromptBorder,
        group: Group::PromptBorder,
        kind: FieldKind::Number {
            step: 10,
            min: 16,
            max: 1000,
        },
    },
    FieldSpec {
        key: FieldKey::PromptLeftGlyphGlyphs,
        label: "leftGlyph.glyphs",
        section: Section::PromptBorder,
        group: Group::PromptBorder,
        kind: FieldKind::Text,
    },
];

const WELCOME_FIELDS: [FieldSpec; 36] = [
    FieldSpec { key: FieldKey::WelcomeMainText, label: "mainText", section: Section::WelcomeScreen, group: Group::WelcomeText, kind: FieldKind::Text },
    FieldSpec { key: FieldKey::WelcomeUrl, label: "url", section: Section::WelcomeScreen, group: Group::WelcomeText, kind: FieldKind::Text },
    FieldSpec { key: FieldKey::WelcomeAnimationStyle, label: "animationStyle", section: Section::WelcomeScreen, group: Group::WelcomeText, kind: FieldKind::Picker(WELCOME_ANIMATION_STYLES) },
    FieldSpec { key: FieldKey::WelcomeAnimationText, label: "animationText", section: Section::WelcomeScreen, group: Group::WelcomeText, kind: FieldKind::Text },
    FieldSpec { key: FieldKey::WelcomeFrameDelayMs, label: "frameDelayMs", section: Section::WelcomeScreen, group: Group::WelcomeText, kind: FieldKind::Number { step: 10, min: 0, max: 1000 } },
    FieldSpec { key: FieldKey::WelcomeFgColor, label: "fgColor", section: Section::WelcomeScreen, group: Group::WelcomeColors, kind: FieldKind::Picker(CATPPUCCIN_MOCHA_COLORS) },
    FieldSpec { key: FieldKey::WelcomeBgColor, label: "bgColor", section: Section::WelcomeScreen, group: Group::WelcomeColors, kind: FieldKind::Picker(CATPPUCCIN_MOCHA_COLORS) },
    FieldSpec { key: FieldKey::WelcomeAccentColor, label: "accentColor", section: Section::WelcomeScreen, group: Group::WelcomeColors, kind: FieldKind::Picker(CATPPUCCIN_MOCHA_COLORS) },
    FieldSpec { key: FieldKey::WelcomeUrlColor, label: "urlColor", section: Section::WelcomeScreen, group: Group::WelcomeColors, kind: FieldKind::Picker(CATPPUCCIN_MOCHA_COLORS) },
    FieldSpec { key: FieldKey::WelcomeAnimationColor, label: "animationColor", section: Section::WelcomeScreen, group: Group::WelcomeColors, kind: FieldKind::Picker(CATPPUCCIN_MOCHA_COLORS) },
    FieldSpec { key: FieldKey::WelcomePaddingTop, label: "paddingTop", section: Section::WelcomeScreen, group: Group::WelcomeLayout, kind: FieldKind::Number { step: 1, min: i64::MIN, max: i64::MAX } },
    FieldSpec { key: FieldKey::WelcomePaddingBottom, label: "paddingBottom", section: Section::WelcomeScreen, group: Group::WelcomeLayout, kind: FieldKind::Number { step: 1, min: i64::MIN, max: i64::MAX } },
    FieldSpec { key: FieldKey::WelcomeBorderStyle, label: "borderStyle", section: Section::WelcomeScreen, group: Group::WelcomeLayout, kind: FieldKind::Picker(WELCOME_BORDER_STYLES) },
    FieldSpec { key: FieldKey::WelcomeBgFillChar, label: "bgFillChar", section: Section::WelcomeScreen, group: Group::WelcomeLayout, kind: FieldKind::Text },
    FieldSpec { key: FieldKey::WelcomeMinTerminalWidth, label: "minTerminalWidth", section: Section::WelcomeScreen, group: Group::WelcomeLayout, kind: FieldKind::Number { step: 1, min: i64::MIN, max: i64::MAX } },
    FieldSpec { key: FieldKey::WelcomeOverlayWidth, label: "overlayWidth", section: Section::WelcomeScreen, group: Group::WelcomeLayout, kind: FieldKind::Number { step: 1, min: i64::MIN, max: i64::MAX } },
    FieldSpec { key: FieldKey::WelcomeCountdown, label: "countdown", section: Section::WelcomeScreen, group: Group::WelcomeBehavior, kind: FieldKind::Number { step: 1, min: i64::MIN, max: i64::MAX } },
    FieldSpec { key: FieldKey::WelcomeDebug, label: "debug", section: Section::WelcomeScreen, group: Group::WelcomeBehavior, kind: FieldKind::Picker(BOOL_OPTIONS) },
    FieldSpec { key: FieldKey::WelcomeEnableScrolling, label: "enableScrolling", section: Section::WelcomeScreen, group: Group::WelcomeBehavior, kind: FieldKind::Picker(BOOL_OPTIONS) },
    FieldSpec { key: FieldKey::WelcomeShowBanner, label: "showBanner", section: Section::WelcomeScreen, group: Group::WelcomeVisibility, kind: FieldKind::Picker(BOOL_OPTIONS) },
    FieldSpec { key: FieldKey::WelcomeShowMainText, label: "showMainText", section: Section::WelcomeScreen, group: Group::WelcomeVisibility, kind: FieldKind::Picker(BOOL_OPTIONS) },
    FieldSpec { key: FieldKey::WelcomeShowUrl, label: "showUrl", section: Section::WelcomeScreen, group: Group::WelcomeVisibility, kind: FieldKind::Picker(BOOL_OPTIONS) },
    FieldSpec { key: FieldKey::WelcomeShowCountdown, label: "showCountdown", section: Section::WelcomeScreen, group: Group::WelcomeVisibility, kind: FieldKind::Picker(BOOL_OPTIONS) },
    FieldSpec { key: FieldKey::WelcomeShowPadding, label: "showPadding", section: Section::WelcomeScreen, group: Group::WelcomeVisibility, kind: FieldKind::Picker(BOOL_OPTIONS) },
    FieldSpec { key: FieldKey::WelcomeShowBorder, label: "showBorder", section: Section::WelcomeScreen, group: Group::WelcomeVisibility, kind: FieldKind::Picker(BOOL_OPTIONS) },
    FieldSpec { key: FieldKey::WelcomeShowInfoPanel, label: "showInfoPanel", section: Section::WelcomeScreen, group: Group::WelcomeInfoPanel, kind: FieldKind::Picker(BOOL_OPTIONS) },
    FieldSpec { key: FieldKey::WelcomeShowVersion, label: "showVersion", section: Section::WelcomeScreen, group: Group::WelcomeInfoPanel, kind: FieldKind::Picker(BOOL_OPTIONS) },
    FieldSpec { key: FieldKey::WelcomeShowModel, label: "showModel", section: Section::WelcomeScreen, group: Group::WelcomeInfoPanel, kind: FieldKind::Picker(BOOL_OPTIONS) },
    FieldSpec { key: FieldKey::WelcomeShowTips, label: "showTips", section: Section::WelcomeScreen, group: Group::WelcomeInfoPanel, kind: FieldKind::Picker(BOOL_OPTIONS) },
    FieldSpec { key: FieldKey::WelcomeShowLoaded, label: "showLoaded", section: Section::WelcomeScreen, group: Group::WelcomeInfoPanel, kind: FieldKind::Picker(BOOL_OPTIONS) },
    FieldSpec { key: FieldKey::WelcomeShowResources, label: "showResources", section: Section::WelcomeScreen, group: Group::WelcomeInfoPanel, kind: FieldKind::Picker(BOOL_OPTIONS) },
    FieldSpec { key: FieldKey::WelcomeShowSessions, label: "showSessions", section: Section::WelcomeScreen, group: Group::WelcomeInfoPanel, kind: FieldKind::Picker(BOOL_OPTIONS) },
    FieldSpec { key: FieldKey::WelcomeModelName, label: "modelName", section: Section::WelcomeScreen, group: Group::WelcomeOverrides, kind: FieldKind::Text },
    FieldSpec { key: FieldKey::WelcomeProviderName, label: "providerName", section: Section::WelcomeScreen, group: Group::WelcomeOverrides, kind: FieldKind::Text },
    FieldSpec { key: FieldKey::WelcomeLogoChar, label: "logoChar", section: Section::WelcomeScreen, group: Group::WelcomeOverrides, kind: FieldKind::Text },
    FieldSpec { key: FieldKey::WelcomeBannerFile, label: "bannerFile", section: Section::WelcomeScreen, group: Group::WelcomeOverrides, kind: FieldKind::Text },
];

#[derive(Debug, Clone)]
struct EditState {
    field: FieldKey,
    buffer: String,
    cursor: usize,
}

#[derive(Debug, Clone)]
struct FilterState {
    buffer: String,
    cursor: usize,
}

#[derive(Debug, Clone)]
struct PickerState {
    field: FieldKey,
    options: Vec<String>,
    selected: usize,
}

#[derive(Debug, Clone)]
enum Mode {
    Normal,
    Editing(EditState),
    Filtering(FilterState),
    Picker(PickerState),
    ErrorScreen { message: String },
}

pub struct TuiApp {
    config_path: PathBuf,
    config: SharedConfig,
    saved_config: SharedConfig,
    section: Section,
    prompt_row: usize,
    welcome_row: usize,
    filter_text: String,
    status: String,
    pending_quit: bool,
    mode: Mode,
}

impl TuiApp {
    pub fn new(config_path: impl AsRef<Path>, config: SharedConfig) -> Self {
        Self {
            config_path: config_path.as_ref().to_path_buf(),
            saved_config: config.clone(),
            config,
            section: Section::PromptBorder,
            prompt_row: 0,
            welcome_row: 0,
            filter_text: String::new(),
            status: String::new(),
            pending_quit: false,
            mode: Mode::Normal,
        }
    }

    pub fn invalid_config(config_path: impl AsRef<Path>, message: String) -> Self {
        Self {
            config_path: config_path.as_ref().to_path_buf(),
            saved_config: SharedConfig::default(),
            config: SharedConfig::default(),
            section: Section::PromptBorder,
            prompt_row: 0,
            welcome_row: 0,
            filter_text: String::new(),
            status: String::new(),
            pending_quit: false,
            mode: Mode::ErrorScreen { message },
        }
    }

    pub fn run<B>(&mut self, terminal: &mut Terminal<B>) -> Result<AppExit>
    where
        B: Backend,
        B::Error: std::error::Error + Send + Sync + 'static,
    {
        loop {
            terminal.draw(|frame| self.draw(frame))?;
            if event::poll(Duration::from_millis(250))? {
                let Event::Key(key) = event::read()? else {
                    continue;
                };
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                if let Some(exit) = self.handle_key(key)? {
                    return Ok(exit);
                }
            }
        }
    }

    pub fn set_section(&mut self, section: Section) {
        self.section = section;
        self.normalize_selection();
    }

    pub fn selected_section(&self) -> Section {
        self.section
    }

    pub fn selected_row(&self) -> usize {
        match self.section {
            Section::PromptBorder => self.prompt_row,
            Section::WelcomeScreen => self.welcome_row,
        }
    }

    pub fn set_selected_row(&mut self, row: usize) {
        let bounded = min(row, self.fields_for_section(self.section).len().saturating_sub(1));
        match self.section {
            Section::PromptBorder => self.prompt_row = bounded,
            Section::WelcomeScreen => self.welcome_row = bounded,
        }
        self.normalize_selection();
    }

    pub fn switch_section(&mut self, direction: Direction) {
        let current_row = self.selected_row();
        self.section = match (self.section, direction) {
            (Section::PromptBorder, Direction::Next) | (Section::PromptBorder, Direction::Previous) => {
                Section::WelcomeScreen
            }
            (Section::WelcomeScreen, Direction::Next) | (Section::WelcomeScreen, Direction::Previous) => {
                Section::PromptBorder
            }
        };
        let max_row = self.fields_for_section(self.section).len().saturating_sub(1);
        match self.section {
            Section::PromptBorder => self.prompt_row = min(current_row, max_row),
            Section::WelcomeScreen => self.welcome_row = min(current_row, max_row),
        }
        self.normalize_selection();
    }

    pub fn page_group(&mut self, direction: Direction) {
        let visible = self.visible_row_indices();
        if visible.is_empty() {
            return;
        }
        let current = self.selected_row();
        let group_starts = self.group_starts(self.section);
        let current_group = group_starts
            .iter()
            .enumerate()
            .filter(|(_, start)| **start <= current)
            .map(|(index, _)| index)
            .last()
            .unwrap_or(0);
        let next_group = match direction {
            Direction::Previous => current_group.saturating_sub(1),
            Direction::Next => min(current_group + 1, group_starts.len().saturating_sub(1)),
        };
        self.set_selected_row(group_starts[next_group]);
    }

    pub fn set_filter_text(&mut self, filter_text: impl Into<String>) {
        self.filter_text = filter_text.into();
        self.normalize_selection();
    }

    pub fn visible_labels(&self) -> Vec<&'static str> {
        self.visible_fields().iter().map(|field| field.label).collect()
    }

    pub fn config(&self) -> &SharedConfig {
        &self.config
    }

    fn handle_key(&mut self, key: KeyEvent) -> Result<Option<AppExit>> {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Ok(Some(match self.mode {
                Mode::ErrorScreen { .. } => AppExit::Failure,
                _ => AppExit::Success,
            }));
        }

        if matches!(self.mode, Mode::ErrorScreen { .. }) {
            return Ok(match key.code {
                KeyCode::Char('q') => Some(AppExit::Failure),
                _ => None,
            });
        }

        let mode = std::mem::replace(&mut self.mode, Mode::Normal);
        match mode {
            Mode::Editing(edit) => return Ok(self.handle_edit_key(edit, key)),
            Mode::Filtering(filter) => {
                self.handle_filter_key(filter, key);
                return Ok(None);
            }
            Mode::Picker(picker) => {
                self.handle_picker_key(picker, key);
                return Ok(None);
            }
            Mode::Normal => {}
            Mode::ErrorScreen { .. } => unreachable!(),
        }

        if !matches!(key.code, KeyCode::Char('q') | KeyCode::Char('s')) {
            self.pending_quit = false;
        }

        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::PageUp => self.page_group(Direction::Previous),
            KeyCode::PageDown => self.page_group(Direction::Next),
            KeyCode::Home => self.jump_to_edge(true),
            KeyCode::End => self.jump_to_edge(false),
            KeyCode::Tab => self.switch_section(Direction::Next),
            KeyCode::BackTab => self.switch_section(Direction::Previous),
            KeyCode::Left | KeyCode::Char('h') => self.adjust_selected(-1),
            KeyCode::Right | KeyCode::Char('l') => self.adjust_selected(1),
            KeyCode::Char('/') => {
                self.mode = Mode::Filtering(FilterState {
                    buffer: self.filter_text.clone(),
                    cursor: self.filter_text.len(),
                });
                self.status = "Filter field names".into();
            }
            KeyCode::Enter => self.activate_selected(),
            KeyCode::Char(' ') => self.activate_picker_selected(),
            KeyCode::Char('r') => self.reset_selected_field(),
            KeyCode::Char('s') => self.save_current_config()?,
            KeyCode::Char('q') => {
                if self.is_dirty() {
                    if self.pending_quit {
                        return Ok(Some(AppExit::Success));
                    }
                    self.pending_quit = true;
                    self.status = "Unsaved changes: press q again to discard or s to save".into();
                } else {
                    return Ok(Some(AppExit::Success));
                }
            }
            _ => {}
        }
        Ok(None)
    }

    fn handle_edit_key(&mut self, mut edit: EditState, key: KeyEvent) -> Option<AppExit> {
        match key.code {
            KeyCode::Left => move_cursor_left(&mut edit.cursor, &edit.buffer),
            KeyCode::Right => move_cursor_right(&mut edit.cursor, &edit.buffer),
            KeyCode::Home => edit.cursor = 0,
            KeyCode::End => edit.cursor = edit.buffer.len(),
            KeyCode::Backspace => delete_left(&mut edit.buffer, &mut edit.cursor),
            KeyCode::Delete => delete_right(&mut edit.buffer, edit.cursor),
            KeyCode::Esc => {
                self.mode = Mode::Normal;
                self.status = format!("Canceled edit for {}", self.field_by_key(edit.field).label);
                return None;
            }
            KeyCode::Enter => {
                let _ = self.commit_edit(edit.field, &edit.buffer);
                self.mode = Mode::Normal;
                return None;
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                edit.buffer.clear();
                edit.cursor = 0;
            }
            KeyCode::Char(ch) if is_printable_char(key) => insert_char(&mut edit.buffer, &mut edit.cursor, ch),
            _ => {}
        }
        self.mode = Mode::Editing(edit);
        None
    }

    fn handle_filter_key(&mut self, mut filter: FilterState, key: KeyEvent) {
        match key.code {
            KeyCode::Left => move_cursor_left(&mut filter.cursor, &filter.buffer),
            KeyCode::Right => move_cursor_right(&mut filter.cursor, &filter.buffer),
            KeyCode::Home => filter.cursor = 0,
            KeyCode::End => filter.cursor = filter.buffer.len(),
            KeyCode::Backspace => delete_left(&mut filter.buffer, &mut filter.cursor),
            KeyCode::Delete => delete_right(&mut filter.buffer, filter.cursor),
            KeyCode::Esc => {
                self.filter_text.clear();
                self.mode = Mode::Normal;
                self.normalize_selection();
                self.status = "Filter cleared".into();
                return;
            }
            KeyCode::Enter => {
                self.filter_text = filter.buffer.clone();
                self.mode = Mode::Normal;
                self.normalize_selection();
                self.status = if self.filter_text.is_empty() {
                    "Filter closed".into()
                } else {
                    format!("Filtering fields by '{}'", self.filter_text)
                };
                return;
            }
            KeyCode::Char(ch) if is_printable_char(key) => insert_char(&mut filter.buffer, &mut filter.cursor, ch),
            _ => {}
        }
        self.filter_text = filter.buffer.clone();
        self.normalize_selection();
        self.mode = Mode::Filtering(filter);
    }

    fn handle_picker_key(&mut self, mut picker: PickerState, key: KeyEvent) {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => picker.selected = picker.selected.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => {
                picker.selected = min(picker.selected + 1, picker.options.len().saturating_sub(1));
            }
            KeyCode::Esc => {
                self.mode = Mode::Normal;
                self.status = format!("Canceled picker for {}", self.field_by_key(picker.field).label);
                return;
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                if let Some(option) = picker.options.get(picker.selected).cloned() {
                    self.apply_picker_value(picker.field, &option);
                }
                self.mode = Mode::Normal;
                return;
            }
            _ => {}
        }
        self.mode = Mode::Picker(picker);
    }

    fn move_selection(&mut self, delta: isize) {
        let visible = self.visible_row_indices();
        if visible.is_empty() {
            return;
        }
        let current = self.selected_row();
        let current_pos = visible.iter().position(|index| *index == current).unwrap_or(0);
        let next_pos = if delta < 0 {
            current_pos.saturating_sub(delta.unsigned_abs())
        } else {
            min(current_pos + delta as usize, visible.len().saturating_sub(1))
        };
        self.set_selected_row(visible[next_pos]);
    }

    fn jump_to_edge(&mut self, first: bool) {
        let visible = self.visible_row_indices();
        if visible.is_empty() {
            return;
        }
        let index = if first { 0 } else { visible.len().saturating_sub(1) };
        self.set_selected_row(visible[index]);
    }

    fn adjust_selected(&mut self, direction: i64) {
        let Some(field) = self.selected_field() else {
            return;
        };
        match field.kind {
            FieldKind::Picker(options) => {
                let current = self.value_string(field.key);
                let current_index = options.iter().position(|option| *option == current).unwrap_or(0);
                let next_index = cycle_index(current_index, options.len(), direction);
                if let Some(option) = options.get(next_index) {
                    self.apply_picker_value(field.key, option);
                }
            }
            FieldKind::Number { step, min, max } => {
                let value = self.number_value(field.key).unwrap_or(0);
                self.set_number_value(field.key, (value + step * direction).clamp(min, max));
            }
            FieldKind::Text => {}
        }
    }

    fn activate_selected(&mut self) {
        let Some(field) = self.selected_field() else {
            return;
        };
        match field.kind {
            FieldKind::Picker(options) => self.open_picker(field.key, options),
            FieldKind::Number { .. } | FieldKind::Text => self.open_editor(field.key),
        }
    }

    fn activate_picker_selected(&mut self) {
        let Some(field) = self.selected_field() else {
            return;
        };
        if let FieldKind::Picker(options) = field.kind {
            self.open_picker(field.key, options);
        }
    }

    fn open_editor(&mut self, field: FieldKey) {
        let buffer = self.value_string(field);
        self.mode = Mode::Editing(EditState {
            field,
            cursor: buffer.len(),
            buffer,
        });
        self.status = format!("Editing {}", self.field_by_key(field).label);
    }

    fn open_picker(&mut self, field: FieldKey, options: &'static [&'static str]) {
        let current = self.value_string(field);
        let selected = options.iter().position(|option| *option == current).unwrap_or(0);
        self.mode = Mode::Picker(PickerState {
            field,
            options: options.iter().map(|option| (*option).to_string()).collect(),
            selected,
        });
        self.status = format!("Choosing {}", self.field_by_key(field).label);
    }

    fn commit_edit(&mut self, field: FieldKey, buffer: &str) -> Result<()> {
        match self.field_by_key(field).kind {
            FieldKind::Text => {
                self.set_text_value(field, buffer.to_string());
                self.status = format!("Updated {}", self.field_by_key(field).label);
                Ok(())
            }
            FieldKind::Number { min, max, .. } => match buffer.parse::<i64>() {
                Ok(value) if (min..=max).contains(&value) => {
                    self.set_number_value(field, value);
                    self.status = format!("Updated {}", self.field_by_key(field).label);
                    Ok(())
                }
                _ => {
                    self.status = format!("Invalid number for {}", self.field_by_key(field).label);
                    Ok(())
                }
            },
            FieldKind::Picker(_) => Ok(()),
        }
    }

    fn save_current_config(&mut self) -> Result<()> {
        self.config.welcome_screen.show_version = self.config.welcome_screen.show_version;
        let _ = info_panel_sections(&self.config.welcome_screen);
        save_shared_config(&self.config_path, &self.config)?;
        self.saved_config = self.config.clone();
        self.pending_quit = false;
        self.status = format!("Saved {}", display_path(&self.config_path));
        Ok(())
    }

    fn reset_selected_field(&mut self) {
        let Some(field) = self.selected_field() else {
            return;
        };
        let default = SharedConfig::default();
        self.apply_default(field.key, &default);
        self.status = format!("Reset {}", field.label);
    }

    fn apply_default(&mut self, field: FieldKey, default: &SharedConfig) {
        match field {
            FieldKey::PromptStyle => self.config.prompt_border.style = default.prompt_border.style.clone(),
            FieldKey::PromptLayout => self.config.prompt_border.layout = default.prompt_border.layout.clone(),
            FieldKey::PromptLeftGlyphFrameMs => self.config.prompt_border.left_glyph_frame_ms = default.prompt_border.left_glyph_frame_ms,
            FieldKey::PromptLeftGlyphGlyphs => self.config.prompt_border.left_glyph_glyphs = default.prompt_border.left_glyph_glyphs.clone(),
            FieldKey::WelcomeMainText => self.config.welcome_screen.main_text = default.welcome_screen.main_text.clone(),
            FieldKey::WelcomeUrl => self.config.welcome_screen.url = default.welcome_screen.url.clone(),
            FieldKey::WelcomeAnimationStyle => self.config.welcome_screen.animation_style = default.welcome_screen.animation_style.clone(),
            FieldKey::WelcomeAnimationText => self.config.welcome_screen.animation_text = default.welcome_screen.animation_text.clone(),
            FieldKey::WelcomeFrameDelayMs => self.config.welcome_screen.frame_delay_ms = default.welcome_screen.frame_delay_ms,
            FieldKey::WelcomeFgColor => self.config.welcome_screen.fg_color = default.welcome_screen.fg_color.clone(),
            FieldKey::WelcomeBgColor => self.config.welcome_screen.bg_color = default.welcome_screen.bg_color.clone(),
            FieldKey::WelcomeAccentColor => self.config.welcome_screen.accent_color = default.welcome_screen.accent_color.clone(),
            FieldKey::WelcomeUrlColor => self.config.welcome_screen.url_color = default.welcome_screen.url_color.clone(),
            FieldKey::WelcomeAnimationColor => self.config.welcome_screen.animation_color = default.welcome_screen.animation_color.clone(),
            FieldKey::WelcomePaddingTop => self.config.welcome_screen.padding_top = default.welcome_screen.padding_top,
            FieldKey::WelcomePaddingBottom => self.config.welcome_screen.padding_bottom = default.welcome_screen.padding_bottom,
            FieldKey::WelcomeBorderStyle => self.config.welcome_screen.border_style = default.welcome_screen.border_style.clone(),
            FieldKey::WelcomeBgFillChar => self.config.welcome_screen.bg_fill_char = default.welcome_screen.bg_fill_char.clone(),
            FieldKey::WelcomeMinTerminalWidth => self.config.welcome_screen.min_terminal_width = default.welcome_screen.min_terminal_width,
            FieldKey::WelcomeOverlayWidth => self.config.welcome_screen.overlay_width = default.welcome_screen.overlay_width,
            FieldKey::WelcomeCountdown => self.config.welcome_screen.countdown = default.welcome_screen.countdown,
            FieldKey::WelcomeDebug => self.config.welcome_screen.debug = default.welcome_screen.debug,
            FieldKey::WelcomeEnableScrolling => self.config.welcome_screen.enable_scrolling = default.welcome_screen.enable_scrolling,
            FieldKey::WelcomeShowBanner => self.config.welcome_screen.show_banner = default.welcome_screen.show_banner,
            FieldKey::WelcomeShowMainText => self.config.welcome_screen.show_main_text = default.welcome_screen.show_main_text,
            FieldKey::WelcomeShowUrl => self.config.welcome_screen.show_url = default.welcome_screen.show_url,
            FieldKey::WelcomeShowCountdown => self.config.welcome_screen.show_countdown = default.welcome_screen.show_countdown,
            FieldKey::WelcomeShowPadding => self.config.welcome_screen.show_padding = default.welcome_screen.show_padding,
            FieldKey::WelcomeShowBorder => self.config.welcome_screen.show_border = default.welcome_screen.show_border,
            FieldKey::WelcomeShowInfoPanel => self.config.welcome_screen.show_info_panel = default.welcome_screen.show_info_panel,
            FieldKey::WelcomeShowVersion => self.config.welcome_screen.show_version = default.welcome_screen.show_version,
            FieldKey::WelcomeShowModel => self.config.welcome_screen.show_model = default.welcome_screen.show_model,
            FieldKey::WelcomeShowTips => self.config.welcome_screen.show_tips = default.welcome_screen.show_tips,
            FieldKey::WelcomeShowLoaded => self.config.welcome_screen.show_loaded = default.welcome_screen.show_loaded,
            FieldKey::WelcomeShowResources => self.config.welcome_screen.show_resources = default.welcome_screen.show_resources,
            FieldKey::WelcomeShowSessions => self.config.welcome_screen.show_sessions = default.welcome_screen.show_sessions,
            FieldKey::WelcomeModelName => self.config.welcome_screen.model_name = default.welcome_screen.model_name.clone(),
            FieldKey::WelcomeProviderName => self.config.welcome_screen.provider_name = default.welcome_screen.provider_name.clone(),
            FieldKey::WelcomeLogoChar => self.config.welcome_screen.logo_char = default.welcome_screen.logo_char.clone(),
            FieldKey::WelcomeBannerFile => self.config.welcome_screen.banner_file = default.welcome_screen.banner_file.clone(),
        }
    }

    fn apply_picker_value(&mut self, field: FieldKey, value: &str) {
        match field {
            FieldKey::PromptStyle => self.config.prompt_border.style = value.to_string(),
            FieldKey::PromptLayout => self.config.prompt_border.layout = value.to_string(),
            FieldKey::WelcomeAnimationStyle => self.config.welcome_screen.animation_style = value.to_string(),
            FieldKey::WelcomeFgColor => self.config.welcome_screen.fg_color = value.to_string(),
            FieldKey::WelcomeBgColor => self.config.welcome_screen.bg_color = value.to_string(),
            FieldKey::WelcomeAccentColor => self.config.welcome_screen.accent_color = value.to_string(),
            FieldKey::WelcomeUrlColor => self.config.welcome_screen.url_color = value.to_string(),
            FieldKey::WelcomeAnimationColor => self.config.welcome_screen.animation_color = value.to_string(),
            FieldKey::WelcomeBorderStyle => self.config.welcome_screen.border_style = value.to_string(),
            FieldKey::WelcomeDebug => self.config.welcome_screen.debug = value == "true",
            FieldKey::WelcomeEnableScrolling => self.config.welcome_screen.enable_scrolling = value == "true",
            FieldKey::WelcomeShowBanner => self.config.welcome_screen.show_banner = value == "true",
            FieldKey::WelcomeShowMainText => self.config.welcome_screen.show_main_text = value == "true",
            FieldKey::WelcomeShowUrl => self.config.welcome_screen.show_url = value == "true",
            FieldKey::WelcomeShowCountdown => self.config.welcome_screen.show_countdown = value == "true",
            FieldKey::WelcomeShowPadding => self.config.welcome_screen.show_padding = value == "true",
            FieldKey::WelcomeShowBorder => self.config.welcome_screen.show_border = value == "true",
            FieldKey::WelcomeShowInfoPanel => self.config.welcome_screen.show_info_panel = value == "true",
            FieldKey::WelcomeShowVersion => self.config.welcome_screen.show_version = value == "true",
            FieldKey::WelcomeShowModel => self.config.welcome_screen.show_model = value == "true",
            FieldKey::WelcomeShowTips => self.config.welcome_screen.show_tips = value == "true",
            FieldKey::WelcomeShowLoaded => self.config.welcome_screen.show_loaded = value == "true",
            FieldKey::WelcomeShowResources => self.config.welcome_screen.show_resources = value == "true",
            FieldKey::WelcomeShowSessions => self.config.welcome_screen.show_sessions = value == "true",
            _ => return,
        }
        self.status = format!("Updated {}", self.field_by_key(field).label);
    }

    fn number_value(&self, field: FieldKey) -> Option<i64> {
        Some(match field {
            FieldKey::PromptLeftGlyphFrameMs => self.config.prompt_border.left_glyph_frame_ms,
            FieldKey::WelcomeFrameDelayMs => self.config.welcome_screen.frame_delay_ms,
            FieldKey::WelcomePaddingTop => self.config.welcome_screen.padding_top,
            FieldKey::WelcomePaddingBottom => self.config.welcome_screen.padding_bottom,
            FieldKey::WelcomeMinTerminalWidth => self.config.welcome_screen.min_terminal_width,
            FieldKey::WelcomeOverlayWidth => self.config.welcome_screen.overlay_width,
            FieldKey::WelcomeCountdown => self.config.welcome_screen.countdown,
            _ => return None,
        })
    }

    fn set_number_value(&mut self, field: FieldKey, value: i64) {
        match field {
            FieldKey::PromptLeftGlyphFrameMs => self.config.prompt_border.left_glyph_frame_ms = value,
            FieldKey::WelcomeFrameDelayMs => self.config.welcome_screen.frame_delay_ms = value,
            FieldKey::WelcomePaddingTop => self.config.welcome_screen.padding_top = value,
            FieldKey::WelcomePaddingBottom => self.config.welcome_screen.padding_bottom = value,
            FieldKey::WelcomeMinTerminalWidth => self.config.welcome_screen.min_terminal_width = value,
            FieldKey::WelcomeOverlayWidth => self.config.welcome_screen.overlay_width = value,
            FieldKey::WelcomeCountdown => self.config.welcome_screen.countdown = value,
            _ => {}
        }
    }

    fn set_text_value(&mut self, field: FieldKey, value: String) {
        match field {
            FieldKey::PromptLeftGlyphGlyphs => self.config.prompt_border.left_glyph_glyphs = value,
            FieldKey::WelcomeMainText => self.config.welcome_screen.main_text = value,
            FieldKey::WelcomeUrl => self.config.welcome_screen.url = value,
            FieldKey::WelcomeAnimationText => self.config.welcome_screen.animation_text = value,
            FieldKey::WelcomeBgFillChar => self.config.welcome_screen.bg_fill_char = value,
            FieldKey::WelcomeModelName => self.config.welcome_screen.model_name = value,
            FieldKey::WelcomeProviderName => self.config.welcome_screen.provider_name = value,
            FieldKey::WelcomeLogoChar => self.config.welcome_screen.logo_char = value,
            FieldKey::WelcomeBannerFile => self.config.welcome_screen.banner_file = value,
            _ => {}
        }
    }

    fn value_string(&self, field: FieldKey) -> String {
        match field {
            FieldKey::PromptStyle => self.config.prompt_border.style.clone(),
            FieldKey::PromptLayout => self.config.prompt_border.layout.clone(),
            FieldKey::PromptLeftGlyphFrameMs => self.config.prompt_border.left_glyph_frame_ms.to_string(),
            FieldKey::PromptLeftGlyphGlyphs => self.config.prompt_border.left_glyph_glyphs.clone(),
            FieldKey::WelcomeMainText => self.config.welcome_screen.main_text.clone(),
            FieldKey::WelcomeUrl => self.config.welcome_screen.url.clone(),
            FieldKey::WelcomeAnimationStyle => self.config.welcome_screen.animation_style.clone(),
            FieldKey::WelcomeAnimationText => self.config.welcome_screen.animation_text.clone(),
            FieldKey::WelcomeFrameDelayMs => self.config.welcome_screen.frame_delay_ms.to_string(),
            FieldKey::WelcomeFgColor => self.config.welcome_screen.fg_color.clone(),
            FieldKey::WelcomeBgColor => self.config.welcome_screen.bg_color.clone(),
            FieldKey::WelcomeAccentColor => self.config.welcome_screen.accent_color.clone(),
            FieldKey::WelcomeUrlColor => self.config.welcome_screen.url_color.clone(),
            FieldKey::WelcomeAnimationColor => self.config.welcome_screen.animation_color.clone(),
            FieldKey::WelcomePaddingTop => self.config.welcome_screen.padding_top.to_string(),
            FieldKey::WelcomePaddingBottom => self.config.welcome_screen.padding_bottom.to_string(),
            FieldKey::WelcomeBorderStyle => self.config.welcome_screen.border_style.clone(),
            FieldKey::WelcomeBgFillChar => self.config.welcome_screen.bg_fill_char.clone(),
            FieldKey::WelcomeMinTerminalWidth => self.config.welcome_screen.min_terminal_width.to_string(),
            FieldKey::WelcomeOverlayWidth => self.config.welcome_screen.overlay_width.to_string(),
            FieldKey::WelcomeCountdown => self.config.welcome_screen.countdown.to_string(),
            FieldKey::WelcomeDebug => self.config.welcome_screen.debug.to_string(),
            FieldKey::WelcomeEnableScrolling => self.config.welcome_screen.enable_scrolling.to_string(),
            FieldKey::WelcomeShowBanner => self.config.welcome_screen.show_banner.to_string(),
            FieldKey::WelcomeShowMainText => self.config.welcome_screen.show_main_text.to_string(),
            FieldKey::WelcomeShowUrl => self.config.welcome_screen.show_url.to_string(),
            FieldKey::WelcomeShowCountdown => self.config.welcome_screen.show_countdown.to_string(),
            FieldKey::WelcomeShowPadding => self.config.welcome_screen.show_padding.to_string(),
            FieldKey::WelcomeShowBorder => self.config.welcome_screen.show_border.to_string(),
            FieldKey::WelcomeShowInfoPanel => self.config.welcome_screen.show_info_panel.to_string(),
            FieldKey::WelcomeShowVersion => self.config.welcome_screen.show_version.to_string(),
            FieldKey::WelcomeShowModel => self.config.welcome_screen.show_model.to_string(),
            FieldKey::WelcomeShowTips => self.config.welcome_screen.show_tips.to_string(),
            FieldKey::WelcomeShowLoaded => self.config.welcome_screen.show_loaded.to_string(),
            FieldKey::WelcomeShowResources => self.config.welcome_screen.show_resources.to_string(),
            FieldKey::WelcomeShowSessions => self.config.welcome_screen.show_sessions.to_string(),
            FieldKey::WelcomeModelName => self.config.welcome_screen.model_name.clone(),
            FieldKey::WelcomeProviderName => self.config.welcome_screen.provider_name.clone(),
            FieldKey::WelcomeLogoChar => self.config.welcome_screen.logo_char.clone(),
            FieldKey::WelcomeBannerFile => self.config.welcome_screen.banner_file.clone(),
        }
    }

    fn draw(&self, frame: &mut Frame) {
        let size = frame.area();
        let layout = Layout::default()
            .direction(LayoutDirection::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(10), Constraint::Length(3)])
            .split(size);

        self.draw_header(frame, layout[0]);
        self.draw_body(frame, layout[1]);
        self.draw_footer(frame, layout[2]);
        self.draw_overlay(frame, size);
    }

    fn draw_header(&self, frame: &mut Frame, area: Rect) {
        let text = vec![
            Line::from(Span::styled(
                "CodeSook OMP Config",
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
            )),
            Line::from(display_path(&self.config_path)),
        ];
        let header = Paragraph::new(text).block(Block::default().borders(Borders::ALL));
        frame.render_widget(header, area);
    }

    fn draw_body(&self, frame: &mut Frame, area: Rect) {
        let columns = Layout::default()
            .direction(LayoutDirection::Horizontal)
            .constraints([Constraint::Length(24), Constraint::Min(30)])
            .split(area);

        let left_lines = vec![
            section_line(Section::PromptBorder, self.section),
            section_line(Section::WelcomeScreen, self.section),
        ];
        let left = Paragraph::new(left_lines).block(Block::default().title("Sections").borders(Borders::ALL));
        frame.render_widget(left, columns[0]);

        let right_area = columns[1];
        let right_block = Block::default()
            .title(match self.section {
                Section::PromptBorder => "Prompt Border",
                Section::WelcomeScreen => "Welcome Screen",
            })
            .borders(Borders::ALL);
        let inner = right_block.inner(right_area);
        frame.render_widget(right_block, right_area);

        let visible = self.visible_fields();
        if visible.is_empty() {
            let empty = Paragraph::new("No fields match filter.")
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true });
            frame.render_widget(empty, inner);
            return;
        }

        let selected_row = self.selected_row();
        let selected_pos = visible
            .iter()
            .position(|field| self.row_index(field.key) == selected_row)
            .unwrap_or(0);
        let viewport_height = inner.height as usize;
        let start = window_start(visible.len(), selected_pos, viewport_height);
        let end = min(start + viewport_height, visible.len());
        let slice = &visible[start..end];
        let label_width = slice
            .iter()
            .map(|field| field.label.width())
            .max()
            .unwrap_or(0)
            .min(24);

        let mut lines = Vec::with_capacity(slice.len());
        for field in slice {
            let selected = self.row_index(field.key) == selected_row;
            let value = self.display_value(field.key);
            let prefix = if selected { "▶" } else { " " };
            let line = format!("{prefix} {label:label_width$} : {value}", label = field.label, label_width = label_width);
            let style = if selected {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            lines.push(Line::from(Span::styled(line, style)));
        }
        frame.render_widget(Paragraph::new(lines), inner);
    }

    fn draw_footer(&self, frame: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(LayoutDirection::Vertical)
            .constraints([Constraint::Length(1), Constraint::Length(2)])
            .split(area);

        frame.render_widget(Paragraph::new(HELP_LINE), chunks[0]);

        let status_text = self.status_line();
        let status = Paragraph::new(status_text)
            .block(Block::default().borders(Borders::TOP))
            .wrap(Wrap { trim: false });
        let input_area = Block::default().borders(Borders::TOP).inner(chunks[1]);
        frame.render_widget(status, chunks[1]);

        match &self.mode {
            Mode::Editing(edit) => {
                let prompt = format!("{}: ", self.field_by_key(edit.field).label);
                let (visible, cursor_col) = visible_input(&edit.buffer, edit.cursor, input_area.width.saturating_sub(prompt.width() as u16) as usize);
                let line = Paragraph::new(format!("{prompt}{visible}"));
                frame.render_widget(line, input_area);
                frame.set_cursor_position((input_area.x + prompt.width() as u16 + cursor_col as u16, input_area.y));
            }
            Mode::Filtering(filter) => {
                let prompt = "Filter: ";
                let (visible, cursor_col) = visible_input(&filter.buffer, filter.cursor, input_area.width.saturating_sub(prompt.width() as u16) as usize);
                let line = Paragraph::new(format!("{prompt}{visible}"));
                frame.render_widget(line, input_area);
                frame.set_cursor_position((input_area.x + prompt.width() as u16 + cursor_col as u16, input_area.y));
            }
            _ => {}
        }
    }

    fn draw_overlay(&self, frame: &mut Frame, area: Rect) {
        match &self.mode {
            Mode::Picker(picker) => {
                let popup = centered_rect(60, min(12, picker.options.len() as u16 + 2), area);
                frame.render_widget(Clear, popup);
                let block = Block::default()
                    .title(format!("Choose {}", self.field_by_key(picker.field).label))
                    .borders(Borders::ALL);
                let inner = block.inner(popup);
                frame.render_widget(block, popup);
                let lines = picker
                    .options
                    .iter()
                    .enumerate()
                    .map(|(index, option)| {
                        let selected = index == picker.selected;
                        let prefix = if selected { "▶ " } else { "  " };
                        let style = if selected {
                            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                        } else {
                            Style::default()
                        };
                        Line::from(Span::styled(format!("{prefix}{option}"), style))
                    })
                    .collect::<Vec<_>>();
                frame.render_widget(Paragraph::new(lines), inner);
            }
            Mode::ErrorScreen { message } => {
                let popup = centered_rect(80, 7, area);
                frame.render_widget(Clear, popup);
                let lines = vec![
                    Line::from(Span::styled(
                        "Configuration Error",
                        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                    )),
                    Line::from(message.as_str()),
                    Line::from("Repair the file or move it aside, then rerun codesook-omp."),
                    Line::from("Press q to exit."),
                ];
                let paragraph = Paragraph::new(lines)
                    .block(Block::default().borders(Borders::ALL))
                    .wrap(Wrap { trim: true });
                frame.render_widget(paragraph, popup);
            }
            Mode::Normal | Mode::Editing(_) | Mode::Filtering(_) => {}
        }
    }

    fn display_value(&self, field: FieldKey) -> String {
        match &self.mode {
            Mode::Editing(edit) if edit.field == field => edit.buffer.clone(),
            _ => {
                let value = self.value_string(field);
                if value.is_empty() {
                    "".into()
                } else {
                    value
                }
            }
        }
    }

    fn status_line(&self) -> String {
        match &self.mode {
            Mode::Editing(_) => "Enter save · Esc cancel · Ctrl-U clear".into(),
            Mode::Filtering(_) => "Type to filter fields · Enter keep · Esc clear".into(),
            Mode::Picker(_) => "↑/↓ move · Enter/Space choose · Esc cancel".into(),
            Mode::ErrorScreen { .. } => String::new(),
            Mode::Normal => {
                if self.status.is_empty() {
                    let dirty = if self.is_dirty() { "unsaved changes" } else { "saved" };
                    format!("{} · infoPanelSections syncs from show* toggles on save", dirty)
                } else {
                    self.status.clone()
                }
            }
        }
    }

    fn field_by_key(&self, key: FieldKey) -> &'static FieldSpec {
        all_fields().iter().find(|field| field.key == key).unwrap()
    }

    fn selected_field(&self) -> Option<&'static FieldSpec> {
        let row = self.selected_row();
        self.fields_for_section(self.section).get(row)
    }

    fn visible_fields(&self) -> Vec<&'static FieldSpec> {
        let filter = self.filter_text.to_lowercase();
        self.fields_for_section(self.section)
            .iter()
            .filter(|field| filter.is_empty() || field.label.to_lowercase().contains(&filter))
            .collect()
    }

    fn visible_row_indices(&self) -> Vec<usize> {
        self.visible_fields().iter().map(|field| self.row_index(field.key)).collect()
    }

    fn normalize_selection(&mut self) {
        let visible = self.visible_row_indices();
        if visible.is_empty() {
            return;
        }
        let current = self.selected_row();
        if visible.contains(&current) {
            return;
        }
        let replacement = *visible.first().unwrap();
        match self.section {
            Section::PromptBorder => self.prompt_row = replacement,
            Section::WelcomeScreen => self.welcome_row = replacement,
        }
    }

    fn fields_for_section(&self, section: Section) -> &'static [FieldSpec] {
        match section {
            Section::PromptBorder => &PROMPT_FIELDS,
            Section::WelcomeScreen => &WELCOME_FIELDS,
        }
    }

    fn row_index(&self, key: FieldKey) -> usize {
        self.fields_for_section(self.section)
            .iter()
            .position(|field| field.key == key)
            .or_else(|| all_fields().iter().position(|field| field.key == key))
            .unwrap_or(0)
    }

    fn group_starts(&self, section: Section) -> Vec<usize> {
        let fields = self.fields_for_section(section);
        let mut starts = Vec::new();
        let mut last_group = None;
        for (index, field) in fields.iter().enumerate() {
            if last_group != Some(field.group) {
                starts.push(index);
                last_group = Some(field.group);
            }
        }
        starts
    }

    fn is_dirty(&self) -> bool {
        self.config != self.saved_config
    }
}

fn all_fields() -> Vec<&'static FieldSpec> {
    PROMPT_FIELDS.iter().chain(WELCOME_FIELDS.iter()).collect()
}

fn is_printable_char(key: KeyEvent) -> bool {
    matches!(key.code, KeyCode::Char(_)) && !key.modifiers.contains(KeyModifiers::CONTROL)
}

fn move_cursor_left(cursor: &mut usize, buffer: &str) {
    if *cursor == 0 {
        return;
    }
    *cursor = buffer[..*cursor]
        .char_indices()
        .last()
        .map(|(index, _)| index)
        .unwrap_or(0);
}

fn move_cursor_right(cursor: &mut usize, buffer: &str) {
    if *cursor >= buffer.len() {
        return;
    }
    let next = buffer[*cursor..]
        .char_indices()
        .nth(1)
        .map(|(offset, _)| *cursor + offset)
        .unwrap_or(buffer.len());
    *cursor = next;
}

fn insert_char(buffer: &mut String, cursor: &mut usize, ch: char) {
    buffer.insert(*cursor, ch);
    *cursor += ch.len_utf8();
}

fn delete_left(buffer: &mut String, cursor: &mut usize) {
    if *cursor == 0 {
        return;
    }
    let start = buffer[..*cursor]
        .char_indices()
        .last()
        .map(|(index, _)| index)
        .unwrap_or(0);
    buffer.drain(start..*cursor);
    *cursor = start;
}

fn delete_right(buffer: &mut String, cursor: usize) {
    if cursor >= buffer.len() {
        return;
    }
    let end = buffer[cursor..]
        .char_indices()
        .nth(1)
        .map(|(offset, _)| cursor + offset)
        .unwrap_or(buffer.len());
    buffer.drain(cursor..end);
}

fn cycle_index(current: usize, len: usize, direction: i64) -> usize {
    if len == 0 {
        return 0;
    }
    if direction < 0 {
        if current == 0 { len - 1 } else { current - 1 }
    } else {
        (current + 1) % len
    }
}

fn section_line(section: Section, selected: Section) -> Line<'static> {
    let label = match section {
        Section::PromptBorder => "Prompt Border",
        Section::WelcomeScreen => "Welcome Screen",
    };
    let style = if section == selected {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };
    Line::from(Span::styled(label, style))
}

fn window_start(total: usize, selected: usize, height: usize) -> usize {
    if total <= height || height == 0 {
        return 0;
    }
    let half = height / 2;
    selected.saturating_sub(half).min(total - height)
}

fn centered_rect(width_percent: u16, height: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(LayoutDirection::Vertical)
        .constraints([
            Constraint::Percentage((100 - min(width_percent, 100)) / 2),
            Constraint::Length(height),
            Constraint::Min(0),
        ])
        .split(area);
    let horizontal = Layout::default()
        .direction(LayoutDirection::Horizontal)
        .constraints([
            Constraint::Percentage((100 - min(width_percent, 100)) / 2),
            Constraint::Percentage(min(width_percent, 100)),
            Constraint::Min(0),
        ])
        .split(vertical[1]);
    horizontal[1]
}

fn visible_input(text: &str, cursor: usize, max_width: usize) -> (String, usize) {
    if max_width == 0 {
        return (String::new(), 0);
    }
    let chars = text.chars().collect::<Vec<_>>();
    let mut cursor_char_index = 0usize;
    let mut byte_total = 0usize;
    for (index, ch) in chars.iter().enumerate() {
        if byte_total >= cursor {
            break;
        }
        byte_total += ch.len_utf8();
        cursor_char_index = index + 1;
    }

    let mut start_char = 0usize;
    loop {
        let visible = chars[start_char..cursor_char_index]
            .iter()
            .map(|ch| ch.width().unwrap_or(0))
            .sum::<usize>();
        if visible < max_width || start_char >= cursor_char_index {
            break;
        }
        start_char += 1;
    }

    let mut rendered = String::new();
    let mut width = 0usize;
    let mut cursor_col = 0usize;
    for (index, ch) in chars.iter().enumerate().skip(start_char) {
        if index == cursor_char_index {
            cursor_col = width;
        }
        let ch_width = ch.width().unwrap_or(0);
        if width + ch_width > max_width {
            break;
        }
        rendered.push(*ch);
        width += ch_width;
    }
    if cursor_char_index == chars.len() {
        cursor_col = width.min(max_width);
    }
    (rendered, cursor_col)
}

fn display_path(path: &Path) -> String {
    if let Ok(default) = default_config_path() {
        if path == default {
            return "~/.config/codesook-omp/config.json".into();
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let home_path = PathBuf::from(&home);
        if let Ok(stripped) = path.strip_prefix(&home_path) {
            return format!("~/{ }", stripped.display()).replace("{ }", "");
        }
    }
    path.display().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_section_keeps_closest_row_position() {
        let mut app = TuiApp::new("/tmp/config.json", SharedConfig::default());
        app.set_selected_row(2);

        app.switch_section(Direction::Next);

        assert_eq!(app.selected_section(), Section::WelcomeScreen);
        assert_eq!(app.selected_row(), 2);

        app.switch_section(Direction::Previous);
        assert_eq!(app.selected_section(), Section::PromptBorder);
        assert_eq!(app.selected_row(), 2);
    }

    #[test]
    fn page_navigation_jumps_between_welcome_groups() {
        let mut app = TuiApp::new("/tmp/config.json", SharedConfig::default());
        app.set_section(Section::WelcomeScreen);
        app.set_selected_row(0);

        app.page_group(Direction::Next);
        assert_eq!(app.selected_row(), 5);

        app.page_group(Direction::Next);
        assert_eq!(app.selected_row(), 10);

        app.page_group(Direction::Previous);
        assert_eq!(app.selected_row(), 5);
    }

    #[test]
    fn filtering_changes_visible_rows_without_mutating_values() {
        let mut app = TuiApp::new("/tmp/config.json", SharedConfig::default());
        let before = app.config().clone();
        app.set_section(Section::WelcomeScreen);

        app.set_filter_text("show");

        assert!(app.visible_labels().iter().all(|label| label.contains("show")));
        assert_eq!(before, *app.config());
    }
}
