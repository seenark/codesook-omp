use anyhow::{anyhow, bail, Context, Result};
use directories::BaseDirs;
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub const PROMPT_BORDER_STYLES: &[&str] = &[
    "round",
    "sharp",
    "heavy",
    "dashed",
    "heavy-dashed",
    "heavy-top",
    "double",
    "double-top",
    "double-side",
    "ascii",
    "block",
    "vertical",
    "double-vertical",
    "horizontal",
    "double-horizontal",
];

pub const PROMPT_BORDER_LAYOUTS: &[&str] = &["full", "bottom", "sides", "top-bottom", "default"];
pub const WELCOME_ANIMATION_STYLES: &[&str] =
    &["wave", "rainbow", "glitch", "matrix", "typewriter", "static"];
pub const WELCOME_BORDER_STYLES: &[&str] = &["rounded", "square", "double", "minimal"];
pub const CATPPUCCIN_MOCHA_COLORS: &[&str] = &[
    "base",
    "mantle",
    "crust",
    "surface0",
    "surface1",
    "surface2",
    "overlay0",
    "overlay1",
    "overlay2",
    "subtext0",
    "subtext1",
    "text",
    "lavender",
    "blue",
    "sapphire",
    "sky",
    "teal",
    "green",
    "yellow",
    "peach",
    "maroon",
    "red",
    "mauve",
    "pink",
    "flamingo",
    "rosewater",
];

const DEFAULT_PROMPT_BORDER_STYLE: &str = "double";
const DEFAULT_PROMPT_BORDER_LAYOUT: &str = "full";
const DEFAULT_PROMPT_BORDER_FRAME_MS: i64 = 70;
const DEFAULT_WELCOME_MAIN_TEXT: &str = "CodeSook";
const DEFAULT_WELCOME_URL: &str = "https://codesook.dev";
const DEFAULT_WELCOME_ANIMATION_STYLE: &str = "rainbow";
const DEFAULT_WELCOME_ANIMATION_TEXT: &str = "Welcome";
const DEFAULT_WELCOME_FRAME_DELAY_MS: i64 = 80;
const DEFAULT_WELCOME_FG_COLOR: &str = "lavender";
const DEFAULT_WELCOME_BG_COLOR: &str = "base";
const DEFAULT_WELCOME_ACCENT_COLOR: &str = "blue";
const DEFAULT_WELCOME_URL_COLOR: &str = "sapphire";
const DEFAULT_WELCOME_ANIMATION_COLOR: &str = "pink";
const DEFAULT_WELCOME_PADDING_TOP: i64 = 2;
const DEFAULT_WELCOME_PADDING_BOTTOM: i64 = 2;
const DEFAULT_WELCOME_BORDER_STYLE: &str = "rounded";
const DEFAULT_WELCOME_MIN_TERMINAL_WIDTH: i64 = 80;
const DEFAULT_WELCOME_OVERLAY_WIDTH: i64 = 120;
const DEFAULT_WELCOME_COUNTDOWN: i64 = -1;
const DEFAULT_WELCOME_LOGO_CHAR: &str = "π";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptBorderSection {
    pub style: String,
    pub layout: String,
    pub left_glyph_frame_ms: i64,
    pub left_glyph_glyphs: String,
}

impl Default for PromptBorderSection {
    fn default() -> Self {
        Self {
            style: DEFAULT_PROMPT_BORDER_STYLE.into(),
            layout: DEFAULT_PROMPT_BORDER_LAYOUT.into(),
            left_glyph_frame_ms: DEFAULT_PROMPT_BORDER_FRAME_MS,
            left_glyph_glyphs: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WelcomeScreenSection {
    pub main_text: String,
    pub url: String,
    pub animation_style: String,
    pub animation_text: String,
    pub frame_delay_ms: i64,
    pub fg_color: String,
    pub bg_color: String,
    pub accent_color: String,
    pub url_color: String,
    pub animation_color: String,
    pub padding_top: i64,
    pub padding_bottom: i64,
    pub border_style: String,
    pub bg_fill_char: String,
    pub min_terminal_width: i64,
    pub overlay_width: i64,
    pub countdown: i64,
    pub debug: bool,
    pub enable_scrolling: bool,
    pub show_banner: bool,
    pub show_main_text: bool,
    pub show_url: bool,
    pub show_countdown: bool,
    pub show_padding: bool,
    pub show_border: bool,
    pub show_info_panel: bool,
    pub show_version: bool,
    pub show_model: bool,
    pub show_tips: bool,
    pub show_loaded: bool,
    pub show_resources: bool,
    pub show_sessions: bool,
    pub model_name: String,
    pub provider_name: String,
    pub logo_char: String,
    pub banner_file: String,
}

impl Default for WelcomeScreenSection {
    fn default() -> Self {
        Self {
            main_text: DEFAULT_WELCOME_MAIN_TEXT.into(),
            url: DEFAULT_WELCOME_URL.into(),
            animation_style: DEFAULT_WELCOME_ANIMATION_STYLE.into(),
            animation_text: DEFAULT_WELCOME_ANIMATION_TEXT.into(),
            frame_delay_ms: DEFAULT_WELCOME_FRAME_DELAY_MS,
            fg_color: DEFAULT_WELCOME_FG_COLOR.into(),
            bg_color: DEFAULT_WELCOME_BG_COLOR.into(),
            accent_color: DEFAULT_WELCOME_ACCENT_COLOR.into(),
            url_color: DEFAULT_WELCOME_URL_COLOR.into(),
            animation_color: DEFAULT_WELCOME_ANIMATION_COLOR.into(),
            padding_top: DEFAULT_WELCOME_PADDING_TOP,
            padding_bottom: DEFAULT_WELCOME_PADDING_BOTTOM,
            border_style: DEFAULT_WELCOME_BORDER_STYLE.into(),
            bg_fill_char: String::new(),
            min_terminal_width: DEFAULT_WELCOME_MIN_TERMINAL_WIDTH,
            overlay_width: DEFAULT_WELCOME_OVERLAY_WIDTH,
            countdown: DEFAULT_WELCOME_COUNTDOWN,
            debug: false,
            enable_scrolling: true,
            show_banner: true,
            show_main_text: true,
            show_url: true,
            show_countdown: true,
            show_padding: true,
            show_border: true,
            show_info_panel: true,
            show_version: true,
            show_model: true,
            show_tips: true,
            show_loaded: true,
            show_resources: true,
            show_sessions: true,
            model_name: String::new(),
            provider_name: String::new(),
            logo_char: DEFAULT_WELCOME_LOGO_CHAR.into(),
            banner_file: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SharedConfig {
    pub prompt_border: PromptBorderSection,
    pub welcome_screen: WelcomeScreenSection,
}

pub fn default_config_path() -> Result<PathBuf> {
    let base_dirs = BaseDirs::new().ok_or_else(|| anyhow!("Could not determine home directory"))?;
    Ok(base_dirs
        .home_dir()
        .join(".config")
        .join("codesook-omp")
        .join("config.json"))
}

pub fn ensure_config_file(path: &Path) -> Result<Value> {
    if path.exists() {
        return load_root_json(path);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create config directory {}", parent.display()))?;
    }
    let default_json = default_root_json();
    write_json(path, &default_json)?;
    Ok(default_json)
}

pub fn load_shared_config(path: &Path) -> Result<SharedConfig> {
    let root = ensure_config_file(path)?;
    root_to_shared_config(&root)
}

pub fn save_shared_config(path: &Path, config: &SharedConfig) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create config directory {}", parent.display()))?;
    }
    let existing = if path.exists() {
        load_root_json(path)?
    } else {
        Value::Object(Map::new())
    };
    let merged = merge_config_value(existing, config)?;
    write_json(path, &merged)
}

pub fn root_to_shared_config(root: &Value) -> Result<SharedConfig> {
    let object = root
        .as_object()
        .ok_or_else(|| anyhow!("Config file must contain a JSON object"))?;
    let prompt_border = object
        .get("promptBorder")
        .and_then(Value::as_object)
        .map(parse_prompt_border)
        .unwrap_or_default();
    let welcome_screen = object
        .get("welcomeScreen")
        .and_then(Value::as_object)
        .map(parse_welcome_screen)
        .unwrap_or_default();
    Ok(SharedConfig {
        prompt_border,
        welcome_screen,
    })
}

pub fn default_root_json() -> Value {
    json!({
        "promptBorder": {
            "style": DEFAULT_PROMPT_BORDER_STYLE,
            "layout": DEFAULT_PROMPT_BORDER_LAYOUT,
            "leftGlyph": {
                "frameMs": DEFAULT_PROMPT_BORDER_FRAME_MS,
                "glyphs": ""
            }
        },
        "welcomeScreen": {
            "mainText": DEFAULT_WELCOME_MAIN_TEXT,
            "url": DEFAULT_WELCOME_URL,
            "animationStyle": DEFAULT_WELCOME_ANIMATION_STYLE,
            "animationText": DEFAULT_WELCOME_ANIMATION_TEXT,
            "frameDelayMs": DEFAULT_WELCOME_FRAME_DELAY_MS,
            "fgColor": DEFAULT_WELCOME_FG_COLOR,
            "bgColor": DEFAULT_WELCOME_BG_COLOR,
            "accentColor": DEFAULT_WELCOME_ACCENT_COLOR,
            "urlColor": DEFAULT_WELCOME_URL_COLOR,
            "animationColor": DEFAULT_WELCOME_ANIMATION_COLOR,
            "paddingTop": DEFAULT_WELCOME_PADDING_TOP,
            "paddingBottom": DEFAULT_WELCOME_PADDING_BOTTOM,
            "borderStyle": DEFAULT_WELCOME_BORDER_STYLE,
            "bgFillChar": "",
            "minTerminalWidth": DEFAULT_WELCOME_MIN_TERMINAL_WIDTH,
            "overlayWidth": DEFAULT_WELCOME_OVERLAY_WIDTH,
            "countdown": DEFAULT_WELCOME_COUNTDOWN,
            "debug": false,
            "enableScrolling": true,
            "showBanner": true,
            "showMainText": true,
            "showUrl": true,
            "showCountdown": true,
            "showPadding": true,
            "showBorder": true,
            "showInfoPanel": true,
            "showVersion": true,
            "showModel": true,
            "showTips": true,
            "showLoaded": true,
            "showResources": true,
            "showSessions": true,
            "infoPanelSections": ["version", "model", "tips", "loaded", "resources", "sessions"],
            "modelName": "",
            "providerName": "",
            "logoChar": DEFAULT_WELCOME_LOGO_CHAR,
            "bannerFile": ""
        }
    })
}

fn load_root_json(path: &Path) -> Result<Value> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("Failed to read config file {}", path.display()))?;
    let parsed: Value = serde_json::from_str(&raw).map_err(|error| {
        anyhow!(
            "Invalid JSON in config file: {} ({})",
            path.display(),
            error
        )
    })?;
    if !parsed.is_object() {
        bail!("Config file must contain a JSON object")
    }
    Ok(parsed)
}

fn parse_prompt_border(value: &Map<String, Value>) -> PromptBorderSection {
    let left_glyph = value.get("leftGlyph").and_then(Value::as_object);
    let style = read_enum(
        value.get("style"),
        PROMPT_BORDER_STYLES,
        DEFAULT_PROMPT_BORDER_STYLE,
    );
    let layout = read_enum(
        value.get("layout"),
        PROMPT_BORDER_LAYOUTS,
        DEFAULT_PROMPT_BORDER_LAYOUT,
    );
    let left_glyph_frame_ms = read_number(left_glyph.and_then(|v| v.get("frameMs")))
        .filter(|value| (16..=1000).contains(value))
        .unwrap_or(DEFAULT_PROMPT_BORDER_FRAME_MS);
    let left_glyph_glyphs = read_string(left_glyph.and_then(|v| v.get("glyphs")), "");
    PromptBorderSection {
        style,
        layout,
        left_glyph_frame_ms,
        left_glyph_glyphs,
    }
}

fn parse_welcome_screen(value: &Map<String, Value>) -> WelcomeScreenSection {
    WelcomeScreenSection {
        main_text: read_string(value.get("mainText"), DEFAULT_WELCOME_MAIN_TEXT),
        url: read_string(value.get("url"), DEFAULT_WELCOME_URL),
        animation_style: read_enum(
            value.get("animationStyle"),
            WELCOME_ANIMATION_STYLES,
            DEFAULT_WELCOME_ANIMATION_STYLE,
        ),
        animation_text: read_string(value.get("animationText"), DEFAULT_WELCOME_ANIMATION_TEXT),
        frame_delay_ms: read_number(value.get("frameDelayMs"))
            .map(|value| value.clamp(0, 1000))
            .unwrap_or(DEFAULT_WELCOME_FRAME_DELAY_MS),
        fg_color: read_enum(value.get("fgColor"), CATPPUCCIN_MOCHA_COLORS, DEFAULT_WELCOME_FG_COLOR),
        bg_color: read_enum(value.get("bgColor"), CATPPUCCIN_MOCHA_COLORS, DEFAULT_WELCOME_BG_COLOR),
        accent_color: read_enum(
            value.get("accentColor"),
            CATPPUCCIN_MOCHA_COLORS,
            DEFAULT_WELCOME_ACCENT_COLOR,
        ),
        url_color: read_enum(value.get("urlColor"), CATPPUCCIN_MOCHA_COLORS, DEFAULT_WELCOME_URL_COLOR),
        animation_color: read_enum(
            value.get("animationColor"),
            CATPPUCCIN_MOCHA_COLORS,
            DEFAULT_WELCOME_ANIMATION_COLOR,
        ),
        padding_top: read_number(value.get("paddingTop")).unwrap_or(DEFAULT_WELCOME_PADDING_TOP),
        padding_bottom: read_number(value.get("paddingBottom")).unwrap_or(DEFAULT_WELCOME_PADDING_BOTTOM),
        border_style: read_enum(
            value.get("borderStyle"),
            WELCOME_BORDER_STYLES,
            DEFAULT_WELCOME_BORDER_STYLE,
        ),
        bg_fill_char: read_string(value.get("bgFillChar"), ""),
        min_terminal_width: read_number(value.get("minTerminalWidth"))
            .unwrap_or(DEFAULT_WELCOME_MIN_TERMINAL_WIDTH),
        overlay_width: read_number(value.get("overlayWidth")).unwrap_or(DEFAULT_WELCOME_OVERLAY_WIDTH),
        countdown: read_number(value.get("countdown")).unwrap_or(DEFAULT_WELCOME_COUNTDOWN),
        debug: read_bool(value.get("debug"), false),
        enable_scrolling: read_bool(value.get("enableScrolling"), true),
        show_banner: read_bool(value.get("showBanner"), true),
        show_main_text: read_bool(value.get("showMainText"), true),
        show_url: read_bool(value.get("showUrl"), true),
        show_countdown: read_bool(value.get("showCountdown"), true),
        show_padding: read_bool(value.get("showPadding"), true),
        show_border: read_bool(value.get("showBorder"), true),
        show_info_panel: read_bool(value.get("showInfoPanel"), true),
        show_version: read_bool(value.get("showVersion"), true),
        show_model: read_bool(value.get("showModel"), true),
        show_tips: read_bool(value.get("showTips"), true),
        show_loaded: read_bool(value.get("showLoaded"), true),
        show_resources: read_bool(value.get("showResources"), true),
        show_sessions: read_bool(value.get("showSessions"), true),
        model_name: read_string(value.get("modelName"), ""),
        provider_name: read_string(value.get("providerName"), ""),
        logo_char: read_string(value.get("logoChar"), DEFAULT_WELCOME_LOGO_CHAR),
        banner_file: read_string(value.get("bannerFile"), ""),
    }
}

fn merge_config_value(existing: Value, config: &SharedConfig) -> Result<Value> {
    let mut root = match existing {
        Value::Object(map) => map,
        _ => bail!("Config file must contain a JSON object"),
    };

    let mut prompt_border = root
        .remove("promptBorder")
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default();
    let mut left_glyph = prompt_border
        .remove("leftGlyph")
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default();
    left_glyph.insert(
        "frameMs".into(),
        Value::from(config.prompt_border.left_glyph_frame_ms.clamp(16, 1000)),
    );
    left_glyph.insert(
        "glyphs".into(),
        Value::from(config.prompt_border.left_glyph_glyphs.clone()),
    );
    prompt_border.insert(
        "style".into(),
        Value::from(valid_or_default(
            &config.prompt_border.style,
            PROMPT_BORDER_STYLES,
            DEFAULT_PROMPT_BORDER_STYLE,
        )),
    );
    prompt_border.insert(
        "layout".into(),
        Value::from(valid_or_default(
            &config.prompt_border.layout,
            PROMPT_BORDER_LAYOUTS,
            DEFAULT_PROMPT_BORDER_LAYOUT,
        )),
    );
    prompt_border.insert("leftGlyph".into(), Value::Object(left_glyph));
    root.insert("promptBorder".into(), Value::Object(prompt_border));

    let mut welcome_screen = root
        .remove("welcomeScreen")
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default();
    welcome_screen.insert("mainText".into(), Value::from(config.welcome_screen.main_text.clone()));
    welcome_screen.insert("url".into(), Value::from(config.welcome_screen.url.clone()));
    welcome_screen.insert(
        "animationStyle".into(),
        Value::from(valid_or_default(
            &config.welcome_screen.animation_style,
            WELCOME_ANIMATION_STYLES,
            DEFAULT_WELCOME_ANIMATION_STYLE,
        )),
    );
    welcome_screen.insert(
        "animationText".into(),
        Value::from(config.welcome_screen.animation_text.clone()),
    );
    welcome_screen.insert(
        "frameDelayMs".into(),
        Value::from(config.welcome_screen.frame_delay_ms.clamp(0, 1000)),
    );
    welcome_screen.insert(
        "fgColor".into(),
        Value::from(valid_or_default(
            &config.welcome_screen.fg_color,
            CATPPUCCIN_MOCHA_COLORS,
            DEFAULT_WELCOME_FG_COLOR,
        )),
    );
    welcome_screen.insert(
        "bgColor".into(),
        Value::from(valid_or_default(
            &config.welcome_screen.bg_color,
            CATPPUCCIN_MOCHA_COLORS,
            DEFAULT_WELCOME_BG_COLOR,
        )),
    );
    welcome_screen.insert(
        "accentColor".into(),
        Value::from(valid_or_default(
            &config.welcome_screen.accent_color,
            CATPPUCCIN_MOCHA_COLORS,
            DEFAULT_WELCOME_ACCENT_COLOR,
        )),
    );
    welcome_screen.insert(
        "urlColor".into(),
        Value::from(valid_or_default(
            &config.welcome_screen.url_color,
            CATPPUCCIN_MOCHA_COLORS,
            DEFAULT_WELCOME_URL_COLOR,
        )),
    );
    welcome_screen.insert(
        "animationColor".into(),
        Value::from(valid_or_default(
            &config.welcome_screen.animation_color,
            CATPPUCCIN_MOCHA_COLORS,
            DEFAULT_WELCOME_ANIMATION_COLOR,
        )),
    );
    welcome_screen.insert("paddingTop".into(), Value::from(config.welcome_screen.padding_top));
    welcome_screen.insert(
        "paddingBottom".into(),
        Value::from(config.welcome_screen.padding_bottom),
    );
    welcome_screen.insert(
        "borderStyle".into(),
        Value::from(valid_or_default(
            &config.welcome_screen.border_style,
            WELCOME_BORDER_STYLES,
            DEFAULT_WELCOME_BORDER_STYLE,
        )),
    );
    welcome_screen.insert(
        "bgFillChar".into(),
        Value::from(config.welcome_screen.bg_fill_char.clone()),
    );
    welcome_screen.insert(
        "minTerminalWidth".into(),
        Value::from(config.welcome_screen.min_terminal_width),
    );
    welcome_screen.insert(
        "overlayWidth".into(),
        Value::from(config.welcome_screen.overlay_width),
    );
    welcome_screen.insert("countdown".into(), Value::from(config.welcome_screen.countdown));
    welcome_screen.insert("debug".into(), Value::from(config.welcome_screen.debug));
    welcome_screen.insert(
        "enableScrolling".into(),
        Value::from(config.welcome_screen.enable_scrolling),
    );
    welcome_screen.insert("showBanner".into(), Value::from(config.welcome_screen.show_banner));
    welcome_screen.insert(
        "showMainText".into(),
        Value::from(config.welcome_screen.show_main_text),
    );
    welcome_screen.insert("showUrl".into(), Value::from(config.welcome_screen.show_url));
    welcome_screen.insert(
        "showCountdown".into(),
        Value::from(config.welcome_screen.show_countdown),
    );
    welcome_screen.insert(
        "showPadding".into(),
        Value::from(config.welcome_screen.show_padding),
    );
    welcome_screen.insert(
        "showBorder".into(),
        Value::from(config.welcome_screen.show_border),
    );
    welcome_screen.insert(
        "showInfoPanel".into(),
        Value::from(config.welcome_screen.show_info_panel),
    );
    welcome_screen.insert(
        "showVersion".into(),
        Value::from(config.welcome_screen.show_version),
    );
    welcome_screen.insert("showModel".into(), Value::from(config.welcome_screen.show_model));
    welcome_screen.insert("showTips".into(), Value::from(config.welcome_screen.show_tips));
    welcome_screen.insert("showLoaded".into(), Value::from(config.welcome_screen.show_loaded));
    welcome_screen.insert(
        "showResources".into(),
        Value::from(config.welcome_screen.show_resources),
    );
    welcome_screen.insert(
        "showSessions".into(),
        Value::from(config.welcome_screen.show_sessions),
    );
    welcome_screen.insert(
        "infoPanelSections".into(),
        Value::Array(
            info_panel_sections(&config.welcome_screen)
                .into_iter()
                .map(Value::from)
                .collect(),
        ),
    );
    welcome_screen.insert(
        "modelName".into(),
        Value::from(config.welcome_screen.model_name.clone()),
    );
    welcome_screen.insert(
        "providerName".into(),
        Value::from(config.welcome_screen.provider_name.clone()),
    );
    welcome_screen.insert(
        "logoChar".into(),
        Value::from(config.welcome_screen.logo_char.clone()),
    );
    welcome_screen.insert(
        "bannerFile".into(),
        Value::from(config.welcome_screen.banner_file.clone()),
    );
    root.insert("welcomeScreen".into(), Value::Object(welcome_screen));

    Ok(Value::Object(root))
}

pub fn info_panel_sections(welcome: &WelcomeScreenSection) -> Vec<String> {
    let mut sections = Vec::new();
    if welcome.show_version {
        sections.push("version".to_string());
    }
    if welcome.show_model {
        sections.push("model".to_string());
    }
    if welcome.show_tips {
        sections.push("tips".to_string());
    }
    if welcome.show_loaded {
        sections.push("loaded".to_string());
    }
    if welcome.show_resources {
        sections.push("resources".to_string());
    }
    if welcome.show_sessions {
        sections.push("sessions".to_string());
    }
    sections
}

fn read_enum(value: Option<&Value>, valid: &[&str], default: &str) -> String {
    value
        .and_then(Value::as_str)
        .filter(|value| valid.contains(value))
        .unwrap_or(default)
        .to_string()
}

fn read_string(value: Option<&Value>, default: &str) -> String {
    value
        .and_then(Value::as_str)
        .unwrap_or(default)
        .to_string()
}

fn read_number(value: Option<&Value>) -> Option<i64> {
    value.and_then(Value::as_i64)
}

fn read_bool(value: Option<&Value>, default: bool) -> bool {
    value.and_then(Value::as_bool).unwrap_or(default)
}

fn valid_or_default(value: &str, valid: &[&str], default: &str) -> String {
    if valid.contains(&value) {
        value.to_string()
    } else {
        default.to_string()
    }
}

fn write_json(path: &Path, json: &Value) -> Result<()> {
    let rendered = serde_json::to_string_pretty(json).context("Failed to serialize config JSON")?;
    fs::write(path, format!("{rendered}\n"))
        .with_context(|| format!("Failed to write config file {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("codesook-omp-{name}-{unique}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn read_json(path: &Path) -> Value {
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
    }

    fn sample_config() -> SharedConfig {
        SharedConfig::default()
    }

    #[test]
    fn creating_missing_config_writes_prompt_border_and_welcome_sections() {
        let dir = temp_dir("missing");
        let path = dir.join("config.json");

        ensure_config_file(&path).unwrap();

        let json = read_json(&path);
        assert!(json.get("promptBorder").is_some());
        assert!(json.get("welcomeScreen").is_some());
    }

    #[test]
    fn saving_prompt_border_changes_preserves_unknown_top_level_and_nested_welcome_keys() {
        let dir = temp_dir("preserve");
        let path = dir.join("config.json");
        fs::write(
            &path,
            serde_json::json!({
                "customTopLevel": { "keep": true },
                "welcomeScreen": {
                    "showVersion": false,
                    "showModel": false,
                    "showTips": false,
                    "showLoaded": false,
                    "showResources": false,
                    "showSessions": false,
                    "unknownNested": "keep-me"
                },
                "promptBorder": {
                    "style": "double",
                    "layout": "full",
                    "leftGlyph": { "frameMs": 70, "glyphs": "" }
                }
            })
            .to_string(),
        )
        .unwrap();

        let mut config = sample_config();
        config.prompt_border.style = "round".into();
        config.prompt_border.layout = "sides".into();
        save_shared_config(&path, &config).unwrap();

        let json = read_json(&path);
        assert_eq!(json["customTopLevel"]["keep"], true);
        assert_eq!(json["welcomeScreen"]["unknownNested"], "keep-me");
        assert_eq!(json["promptBorder"]["style"], "round");
        assert_eq!(json["promptBorder"]["layout"], "sides");
    }

    #[test]
    fn invalid_json_returns_error_and_leaves_file_bytes_unchanged() {
        let dir = temp_dir("invalid");
        let path = dir.join("config.json");
        fs::write(&path, "{").unwrap();
        let before = fs::read(&path).unwrap();

        let error = load_shared_config(&path).unwrap_err();
        let after = fs::read(&path).unwrap();

        assert!(error.to_string().contains("Invalid JSON in config file:"));
        assert_eq!(before, after);
    }

    #[test]
    fn welcome_booleans_serialize_info_panel_sections_in_fixed_order() {
        let dir = temp_dir("sections");
        let path = dir.join("config.json");
        let mut config = sample_config();
        config.welcome_screen.show_version = true;
        config.welcome_screen.show_model = false;
        config.welcome_screen.show_tips = true;
        config.welcome_screen.show_loaded = false;
        config.welcome_screen.show_resources = true;
        config.welcome_screen.show_sessions = true;

        save_shared_config(&path, &config).unwrap();

        let json = read_json(&path);
        assert_eq!(
            json["welcomeScreen"]["infoPanelSections"],
            serde_json::json!(["version", "tips", "resources", "sessions"])
        );
    }
}
