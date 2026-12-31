//! Studio workstation: menu bar, task sidebar, project stage, help dialogs.
//!
//! Every project action goes through `StudioApp::app_dispatch` (core `dispatch`).
//! Layout toggles stay in the window. PhotoCraft and VectorCraft edit natives.
//! Chrome text is English-as-key: `tl!`/`tlf!`/`tln!` resolve it per locale
//! from the catalogs in `studiocraft-core/i18n`.
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(clippy::unimplemented)]
#![deny(clippy::todo)]

use eframe::egui;
use serde_json::{json, Value};
use studiocraft_core::dispatch;
use studiocraft_core::i18n::{self, Lang};

const MENU_TITLES: [&str; 8] = [
    "File", "Edit", "View", "Insert", "Modify", "Commands", "Window", "Help",
];

const HELP_ITEMS: [&str; 11] = [
    "Command Palette...",
    "Keyboard Shortcuts...",
    "Getting Started...",
    "Usage (GUI, CLI & MCP)...",
    "Tips & Tricks...",
    "Common Pitfalls & Safety...",
    "Planned Extensions...",
    "Bundled Skills...",
    "Project Files & Docs...",
    "Licenses & Notices...",
    "About StudioCraft",
];

const COMPANION_KINDS: &[&str] = &[
    "design", "pdf", "word", "deck", "grid", "effect", "film", "cad", "sound",
];

const TASKS: &[(&str, &str)] = &[
    ("photo-vector-roundtrip", "Photo <-> Vector safe round-trip"),
    (
        "safe-handoff-gate",
        "Read a blocked handoff without losing work",
    ),
    (
        "companion-link",
        "Attach a Design/Pdf/Word/Deck companion as linked preview",
    ),
    ("rescue-blocked", "Recover after a failed handoff"),
    ("project-hygiene", "Keep a project saveable and reopenable"),
    (
        "studio-chat-recipe",
        "Ask the local LLM about a handoff with project context",
    ),
];

struct Cmd {
    id: &'static str,
    menu: &'static str,
    label: &'static str,
}

const CMDS: &[Cmd] = &[
    Cmd {
        id: "file.new",
        menu: "File",
        label: "New Project",
    },
    Cmd {
        id: "file.open",
        menu: "File",
        label: "Open Project",
    },
    Cmd {
        id: "file.save",
        menu: "File",
        label: "Save",
    },
    Cmd {
        id: "file.export",
        menu: "File",
        label: "Export Composite Preview",
    },
    Cmd {
        id: "file.close",
        menu: "File",
        label: "Close Project",
    },
    Cmd {
        id: "file.quit",
        menu: "File",
        label: "Quit",
    },
    Cmd {
        id: "edit.undo",
        menu: "Edit",
        label: "Undo",
    },
    Cmd {
        id: "edit.redo",
        menu: "Edit",
        label: "Redo",
    },
    Cmd {
        id: "edit.cut",
        menu: "Edit",
        label: "Cut",
    },
    Cmd {
        id: "edit.copy",
        menu: "Edit",
        label: "Copy",
    },
    Cmd {
        id: "edit.paste",
        menu: "Edit",
        label: "Paste",
    },
    Cmd {
        id: "edit.select",
        menu: "Edit",
        label: "Select All",
    },
    Cmd {
        id: "edit.prefs",
        menu: "Edit",
        label: "Preferences...",
    },
    Cmd {
        id: "view.zoom_in",
        menu: "View",
        label: "Zoom In",
    },
    Cmd {
        id: "view.zoom_out",
        menu: "View",
        label: "Zoom Out",
    },
    Cmd {
        id: "view.fit",
        menu: "View",
        label: "Fit to Window",
    },
    Cmd {
        id: "view.actual",
        menu: "View",
        label: "Reset Zoom (100%)",
    },
    Cmd {
        id: "view.lanes",
        menu: "View",
        label: "Stage Lanes",
    },
    Cmd {
        id: "view.tasks",
        menu: "View",
        label: "Tasks Sidebar",
    },
    Cmd {
        id: "view.dark",
        menu: "View",
        label: "Dark",
    },
    Cmd {
        id: "view.light",
        menu: "View",
        label: "Light",
    },
    Cmd {
        id: "insert.attach",
        menu: "Insert",
        label: "Attach Companion",
    },
    Cmd {
        id: "insert.design",
        menu: "Insert",
        label: "Link design companion",
    },
    Cmd {
        id: "insert.pdf",
        menu: "Insert",
        label: "Link pdf companion",
    },
    Cmd {
        id: "insert.word",
        menu: "Insert",
        label: "Link word companion",
    },
    Cmd {
        id: "insert.deck",
        menu: "Insert",
        label: "Link deck companion",
    },
    Cmd {
        id: "insert.grid",
        menu: "Insert",
        label: "Link grid companion",
    },
    Cmd {
        id: "insert.effect",
        menu: "Insert",
        label: "Link effect companion",
    },
    Cmd {
        id: "insert.film",
        menu: "Insert",
        label: "Link film companion",
    },
    Cmd {
        id: "insert.cad",
        menu: "Insert",
        label: "Link cad companion",
    },
    Cmd {
        id: "insert.sound",
        menu: "Insert",
        label: "Link sound companion",
    },
    Cmd {
        id: "modify.reconcile",
        menu: "Modify",
        label: "Reconcile Manifest",
    },
    Cmd {
        id: "modify.bump",
        menu: "Modify",
        label: "Bump Revision",
    },
    Cmd {
        id: "cmd.to_vector",
        menu: "Commands",
        label: "Handoff to VectorCraft",
    },
    Cmd {
        id: "cmd.to_photo",
        menu: "Commands",
        label: "Handoff to PhotoCraft",
    },
    Cmd {
        id: "cmd.validate",
        menu: "Commands",
        label: "Validate Project",
    },
    Cmd {
        id: "cmd.list",
        menu: "Commands",
        label: "List Projects",
    },
    Cmd {
        id: "cmd.refresh",
        menu: "Commands",
        label: "Refresh Engine Status",
    },
    Cmd {
        id: "win.reset",
        menu: "Window",
        label: "Reset Panel Layout",
    },
    Cmd {
        id: "win.tasks",
        menu: "Window",
        label: "Tasks",
    },
    Cmd {
        id: "win.lanes",
        menu: "Window",
        label: "Stage Lanes",
    },
    Cmd {
        id: "win.handoff",
        menu: "Window",
        label: "Handoff Dock",
    },
    Cmd {
        id: "win.adapters",
        menu: "Window",
        label: "Adapters",
    },
    Cmd {
        id: "win.chat",
        menu: "Window",
        label: "Chat",
    },
    Cmd {
        id: "win.logs",
        menu: "Window",
        label: "Logs",
    },
    Cmd {
        id: "help.palette",
        menu: "Help",
        label: HELP_ITEMS[0],
    },
    Cmd {
        id: "help.keys",
        menu: "Help",
        label: HELP_ITEMS[1],
    },
    Cmd {
        id: "help.getting",
        menu: "Help",
        label: HELP_ITEMS[2],
    },
    Cmd {
        id: "help.usage",
        menu: "Help",
        label: HELP_ITEMS[3],
    },
    Cmd {
        id: "help.tips",
        menu: "Help",
        label: HELP_ITEMS[4],
    },
    Cmd {
        id: "help.pitfalls",
        menu: "Help",
        label: HELP_ITEMS[5],
    },
    Cmd {
        id: "help.planned",
        menu: "Help",
        label: HELP_ITEMS[6],
    },
    Cmd {
        id: "help.skills",
        menu: "Help",
        label: HELP_ITEMS[7],
    },
    Cmd {
        id: "help.docs",
        menu: "Help",
        label: HELP_ITEMS[8],
    },
    Cmd {
        id: "help.licenses",
        menu: "Help",
        label: HELP_ITEMS[9],
    },
    Cmd {
        id: "help.about",
        menu: "Help",
        label: HELP_ITEMS[10],
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum ThemeMode {
    Dark,
    Light,
    System,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dialog {
    Palette,
    Shortcuts,
    Getting,
    Usage,
    Tips,
    Pitfalls,
    Planned,
    Skills,
    Docs,
    Licenses,
    About,
    Preferences,
}

struct Keys {
    escape: bool,
    quit: bool,
    new_project: bool,
    open: bool,
    save: bool,
    close: bool,
    palette: bool,
    help: bool,
    export: bool,
    undo: bool,
    redo: bool,
    cut: bool,
    copy: bool,
    paste: bool,
    select_all: bool,
    prefs: bool,
    zoom_in: bool,
    zoom_out: bool,
    zoom_fit: bool,
    zoom_actual: bool,
}

fn harsh_visuals() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    let ink = egui::Color32::from_rgb(242, 246, 252);
    v.override_text_color = Some(ink);
    v.weak_text_color = Some(egui::Color32::from_rgb(203, 213, 225));
    v.panel_fill = egui::Color32::from_rgb(10, 13, 18);
    v.extreme_bg_color = egui::Color32::from_rgb(10, 13, 18);
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, ink);
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, ink);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, egui::Color32::WHITE);
    v.widgets.active.fg_stroke = egui::Stroke::new(1.5, egui::Color32::WHITE);
    v.widgets.noninteractive.bg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(38, 54, 84));
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(48, 66, 102));
    v
}

fn light_visuals() -> egui::Visuals {
    let mut v = egui::Visuals::light();
    let ink = egui::Color32::from_rgb(15, 23, 42);
    v.override_text_color = Some(ink);
    v.weak_text_color = Some(egui::Color32::from_rgb(51, 65, 85));
    v.panel_fill = egui::Color32::from_rgb(248, 250, 252);
    v.extreme_bg_color = egui::Color32::from_rgb(241, 245, 249);
    v
}

/// Hovering another top title while a menu is open switches to that title.
fn switch_on_hover(ctx: &egui::Context, titles: &[egui::Response]) {
    let is_open =
        |t: &egui::Response| egui::Popup::is_id_open(ctx, egui::Popup::default_response_id(t));
    if !titles.iter().any(&is_open) {
        return;
    }
    if let Some(title) = titles
        .iter()
        .find(|t| t.hovered() && !t.clicked() && !is_open(t))
    {
        egui::Popup::open_id(ctx, egui::Popup::default_response_id(title));
    }
}

fn handle_zoom(ctx: &egui::Context) {
    let scroll_y = ctx.input(|i| {
        if i.modifiers.ctrl || i.modifiers.command {
            i.smooth_scroll_delta.y
        } else {
            0.0
        }
    });
    if scroll_y.abs() > 0.0 {
        let step = if scroll_y > 0.0 {
            1.1_f32
        } else {
            1.0 / 1.1_f32
        };
        let next = (ctx.zoom_factor() * step).clamp(0.6, 2.5);
        ctx.set_zoom_factor(next);
    }
}

fn provider_defaults(provider: &str) -> (&'static str, &'static str) {
    match provider {
        "ollama" => ("http://127.0.0.1:11434/v1", "gemma4:12b"),
        "lmstudio" => ("http://127.0.0.1:1234/v1", "gpt-4o-mini"),
        "openai" => ("https://api.openai.com/v1", "gpt-4o-mini"),
        "anthropic" => ("https://api.anthropic.com", "claude-sonnet-4-20250514"),
        _ => ("", ""),
    }
}

/// Vector-painted Sun / Crescent Moon theme button (ASCII-safe, no emoji font).
/// Shows the Sun in Dark mode (click to go Light) and the Moon otherwise.
fn theme_toggle_button(ui: &mut egui::Ui, mode: &mut ThemeMode) -> bool {
    let dark = *mode != ThemeMode::Light;
    let size = egui::vec2(28.0, 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&resp);
        ui.painter().rect(
            rect,
            egui::CornerRadius::same(6),
            visuals.bg_fill,
            visuals.bg_stroke,
            egui::StrokeKind::Inside,
        );
        let center = rect.center();
        let painter = ui.painter();
        if dark {
            let sun = egui::Color32::from_rgb(251, 191, 36);
            painter.circle_filled(center, 4.5, sun);
            for i in 0..8 {
                let angle = (i as f32) * std::f32::consts::TAU / 8.0;
                let dir = egui::vec2(angle.cos(), angle.sin());
                painter.line_segment(
                    [center + dir * 6.5, center + dir * 9.2],
                    egui::Stroke::new(1.6, sun),
                );
            }
        } else {
            let moon = egui::Color32::from_rgb(51, 65, 85);
            painter.circle_filled(center, 6.5, moon);
            painter.circle_filled(center + egui::vec2(3.0, -2.2), 5.5, visuals.bg_fill);
        }
    }
    let clicked = resp.on_hover_text("Toggle Light / Dark theme").clicked();
    if clicked {
        *mode = if dark {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };
    }
    clicked
}

/// Zoom pill: shows the current zoom percent, click resets to 100%.
fn zoom_pill(ui: &mut egui::Ui) -> bool {
    let pct = (ui.ctx().zoom_factor() * 100.0).round() as i32;
    ui.button(format!("Zoom {pct}%")).clicked()
}

fn poll_keys(ctx: &egui::Context) -> Keys {
    ctx.input(|i| {
        let cmd = i.modifiers.command;
        let shift = i.modifiers.shift;
        Keys {
            escape: i.key_pressed(egui::Key::Escape),
            quit: cmd && i.key_pressed(egui::Key::Q),
            new_project: cmd && i.key_pressed(egui::Key::N),
            open: cmd && i.key_pressed(egui::Key::O),
            save: cmd && i.key_pressed(egui::Key::S),
            close: cmd && i.key_pressed(egui::Key::W),
            palette: (cmd && i.key_pressed(egui::Key::K))
                || (cmd && shift && i.key_pressed(egui::Key::P)),
            help: i.key_pressed(egui::Key::F1),
            export: cmd && i.key_pressed(egui::Key::E),
            undo: cmd && !shift && i.key_pressed(egui::Key::Z),
            redo: cmd && i.key_pressed(egui::Key::Y),
            cut: cmd && i.key_pressed(egui::Key::X),
            copy: cmd && i.key_pressed(egui::Key::C),
            paste: cmd && i.key_pressed(egui::Key::V),
            select_all: cmd && i.key_pressed(egui::Key::A),
            prefs: cmd && i.key_pressed(egui::Key::Comma),
            zoom_in: cmd && (i.key_pressed(egui::Key::Equals) || i.key_pressed(egui::Key::Plus)),
            zoom_out: cmd && i.key_pressed(egui::Key::Minus),
            zoom_fit: cmd && i.key_pressed(egui::Key::Num0),
            zoom_actual: cmd && i.key_pressed(egui::Key::Num1),
        }
    })
}

fn is_allowed(v: &Value) -> bool {
    v.get("allowed").and_then(Value::as_bool).unwrap_or(false)
}

fn both_allowed(left: &Value, right: &Value) -> bool {
    is_allowed(left) && is_allowed(right)
}

fn json_str<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn engine_status(status: &Value, key: &str) -> String {
    status
        .get("engines")
        .and_then(|e| e.get(key))
        .and_then(|e| e.get("status"))
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_string()
}

fn clip_chars(text: &str, max: usize) -> String {
    let mut out = String::new();
    for (i, ch) in text.chars().enumerate() {
        if i >= max {
            out.push_str("...");
            break;
        }
        out.push(ch);
    }
    out
}

fn task_rows(skills: &Value) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    if let Some(arr) = skills.get("skills").and_then(Value::as_array) {
        for skill in arr {
            let id = json_str(skill, "id");
            if id.is_empty() {
                continue;
            }
            let title = skill.get("title").and_then(Value::as_str).unwrap_or(id);
            rows.push((id.to_string(), title.to_string()));
        }
    }
    if rows.is_empty() {
        for (id, title) in TASKS {
            rows.push(((*id).to_string(), (*title).to_string()));
        }
    }
    rows
}

fn shell_check() -> Result<(), String> {
    if MENU_TITLES.len() != 8 {
        return Err("menu bar is not 8 titles".into());
    }
    for title in MENU_TITLES {
        if !CMDS.iter().any(|cmd| cmd.menu == title) {
            return Err(format!("menu {title} has no commands"));
        }
    }
    let help: Vec<&str> = CMDS
        .iter()
        .filter(|cmd| cmd.menu == "Help")
        .map(|cmd| cmd.label)
        .collect();
    if help != HELP_ITEMS {
        return Err(format!("help suite drifted: {help:?}"));
    }
    let skills = dispatch("skills_list", &json!({})).map_err(|e| e.to_string())?;
    let mut ids = Vec::new();
    if let Some(arr) = skills.get("skills").and_then(Value::as_array) {
        for skill in arr {
            ids.push(json_str(skill, "id").to_string());
        }
    }
    let want: Vec<String> = TASKS.iter().map(|(id, _)| (*id).to_string()).collect();
    if ids != want {
        return Err(format!(
            "task sidebar drifted from skills: {ids:?} vs {want:?}"
        ));
    }
    Ok(())
}

fn menu_item(ui: &mut egui::Ui, label: &str) -> bool {
    let clicked = ui.button(label).clicked();
    if clicked {
        ui.close();
    }
    clicked
}

pub struct StudioApp {
    dialog: Option<Dialog>,
    show_tasks: bool,
    show_lanes: bool,
    show_handoff: bool,
    show_logs: bool,
    show_adapters: bool,
    show_chat: bool,
    theme_mode: ThemeMode,
    status: Value,
    caps: Value,
    skills: Value,
    log: Vec<String>,
    status_line: String,
    scan_root: String,
    new_path: String,
    new_name: String,
    project_path: String,
    loaded: Value,
    recent: Vec<String>,
    clipboard: String,
    palette_query: String,
    hf_from: String,
    hf_to: String,
    hf_unsaved: bool,
    hf_unsupported: bool,
    hf_result: Value,
    llm_provider: String,
    llm_base: String,
    llm_model: String,
    llm_key: String,
    llm_models: Vec<String>,
    llm_system: String,
    llm_message: String,
    llm_reply: String,
    llm_status: String,
    active_task: String,
    task_detail: Value,
    comp_path: String,
    comp_kind: String,
    last_list: Value,
    /// "auto" follows the system language; anything else is an explicit code.
    locale: String,
}

impl StudioApp {
    fn loc(&self) -> Lang {
        let setting = self.locale.trim().to_ascii_lowercase();
        let lang = if setting.is_empty() || setting == "auto" {
            i18n::system_lang()
        } else {
            Lang::from_code(&setting)
        };
        // A CJK locale on a machine with no CJK face would draw boxes;
        // fall back to English rather than offering what cannot render.
        if matches!(lang, Lang::Ja | Lang::Ko | Lang::Zh) && !craft_fonts::cjk_available() {
            Lang::En
        } else {
            lang
        }
    }

    /// Locales the picker offers: complete catalogs, minus any whose script
    /// this machine cannot draw.
    fn offered_locales() -> Vec<Lang> {
        i18n::offered()
            .iter()
            .copied()
            .filter(|lang| {
                !matches!(lang, Lang::Ja | Lang::Ko | Lang::Zh) || craft_fonts::cjk_available()
            })
            .collect()
    }

    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        cc.egui_ctx.set_visuals(harsh_visuals());
        // Fonts before the first frame: without them a CJK or Cyrillic name
        // draws as boxes.
        craft_fonts::install(&cc.egui_ctx);
        let status =
            dispatch("status", &json!({})).unwrap_or_else(|e| json!({"error": e.to_string()}));
        let caps = dispatch("adapter_caps", &json!({}))
            .unwrap_or_else(|e| json!({"error": e.to_string()}));
        let skills =
            dispatch("skills_list", &json!({})).unwrap_or_else(|e| json!({"error": e.to_string()}));
        Self {
            dialog: None,
            show_tasks: true,
            show_lanes: true,
            show_handoff: true,
            show_logs: true,
            show_adapters: true,
            show_chat: false,
            theme_mode: ThemeMode::Dark,
            status,
            caps,
            skills,
            log: vec!["StudioCraft ready. Shared project host, photo <-> vector editable.".into()],
            status_line: "Shared project host. PhotoCraft and VectorCraft edit the natives.".into(),
            scan_root: "D:/tmp".into(),
            new_path: "D:/tmp/demo.studiocraft".into(),
            new_name: "demo".into(),
            project_path: "D:/tmp/demo.studiocraft".into(),
            loaded: Value::Null,
            recent: Vec::new(),
            clipboard: String::new(),
            palette_query: String::new(),
            hf_from: "photo".into(),
            hf_to: "vector".into(),
            hf_unsaved: false,
            hf_unsupported: false,
            hf_result: Value::Null,
            llm_provider: "ollama".into(),
            llm_base: "http://127.0.0.1:11434/v1".into(),
            llm_model: "gemma4:12b".into(),
            llm_key: String::new(),
            llm_models: Vec::new(),
            llm_system: "You advise on StudioCraft handoffs. The gate decides; chat never overrides allowed:false.".into(),
            llm_message: "How do I do a safe photo to vector round-trip?".into(),
            llm_reply: String::new(),
            llm_status: String::new(),
            active_task: String::new(),
            task_detail: Value::Null,
            comp_path: String::new(),
            comp_kind: "design".into(),
            last_list: Value::Null,
            locale: "auto".to_string(),
        }
    }

    pub fn app_dispatch(op: &str, args: &Value) -> Result<Value, String> {
        dispatch(op, args).map_err(|e| e.to_string())
    }

    fn note(&mut self, line: impl Into<String>) {
        self.status_line = line.into();
    }

    fn push_log(&mut self, line: String) {
        self.log.push(line);
        while self.log.len() > 200 {
            self.log.remove(0);
        }
    }

    fn remember(&mut self, path: &str) {
        if path.is_empty() {
            return;
        }
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_string());
        self.recent.truncate(8);
    }

    fn apply_theme(&self, ctx: &egui::Context) {
        // Fix the theme first: otherwise the system theme replaces these colours.
        ctx.set_theme(match self.theme_mode {
            ThemeMode::Light => egui::Theme::Light,
            ThemeMode::Dark | ThemeMode::System => egui::Theme::Dark,
        });
        match self.theme_mode {
            ThemeMode::Dark => ctx.set_visuals(harsh_visuals()),
            ThemeMode::Light => ctx.set_visuals(light_visuals()),
            // No OS query in this build: System records the intent and
            // resolves to Dark until the OS-theme wiring lands (HELP 6.3).
            ThemeMode::System => ctx.set_visuals(harsh_visuals()),
        }
    }

    fn theme_label(&self) -> &'static str {
        match self.theme_mode {
            ThemeMode::Dark => "Dark",
            ThemeMode::Light => "Light",
            ThemeMode::System => "System",
        }
    }

    fn zoom_by(&self, ctx: &egui::Context, step: f32) {
        let next = (ctx.zoom_factor() * step).clamp(0.6, 2.5);
        ctx.set_zoom_factor(next);
    }

    fn reset_layout(&mut self) {
        self.show_tasks = true;
        self.show_lanes = true;
        self.show_handoff = true;
        self.show_logs = true;
        self.show_adapters = true;
        self.show_chat = false;
        self.note("Panel layout reset");
    }

    fn act_new(&mut self) {
        let args = json!({"path": self.new_path, "name": self.new_name});
        match Self::app_dispatch("project_init", &args) {
            Ok(v) => {
                self.project_path.clone_from(&self.new_path);
                self.remember(&self.project_path.clone());
                let shown = json_str(&v, "path").to_string();
                self.loaded = v;
                self.push_log(format!("init ok: {shown}"));
                self.note(format!("Created {shown}"));
            }
            Err(e) => {
                self.push_log(format!("init error: {e}"));
                self.note(format!("Create failed: {e}"));
            }
        }
    }

    fn act_open(&mut self) {
        let args = json!({"path": self.project_path});
        match Self::app_dispatch("project_open", &args) {
            Ok(v) => {
                let rev = v
                    .get("manifest")
                    .and_then(|m| m.get("revision"))
                    .and_then(Value::as_i64)
                    .unwrap_or(0);
                self.remember(&self.project_path.clone());
                self.loaded = v;
                self.push_log(format!("open ok rev={rev}"));
                self.note(format!("Opened {} at revision {rev}", self.project_path));
            }
            Err(e) => {
                self.push_log(format!("open error: {e}"));
                self.note(format!("Open failed: {e}"));
            }
        }
    }

    fn act_close(&mut self) {
        self.loaded = Value::Null;
        self.note("Closed project. The folder on disk is unchanged.");
        self.push_log("close project".into());
    }

    fn act_export(&mut self) {
        let root = self.project_path.trim_end_matches(['/', '\\']);
        self.note(format!(
            "Composite preview is {root}/composite.png. StudioCraft does not flatten natives or overwrite the project."
        ));
    }

    fn act_list(&mut self) {
        let args = json!({"root": self.scan_root});
        match Self::app_dispatch("project_list", &args) {
            Ok(v) => {
                let n = v.get("count").and_then(Value::as_i64).unwrap_or(0);
                self.last_list = v;
                self.push_log(format!("list count={n}"));
                self.note(format!("Found {n} projects under {}", self.scan_root));
            }
            Err(e) => {
                self.push_log(format!("list error: {e}"));
                self.note(format!("List failed: {e}"));
            }
        }
    }

    fn gate(&mut self, from: &str, to: &str) -> Result<Value, String> {
        self.hf_from = from.to_string();
        self.hf_to = to.to_string();
        let args = json!({
            "project": self.project_path,
            "from": from,
            "to": to,
            "unsaved": self.hf_unsaved,
            "unsupported": self.hf_unsupported,
        });
        match Self::app_dispatch("handoff_check", &args) {
            Ok(v) => {
                let allowed = is_allowed(&v);
                self.hf_result = v.clone();
                self.push_log(format!("handoff {from} -> {to} allowed={allowed}"));
                self.note(format!("Handoff {from} -> {to} allowed={allowed}"));
                Ok(v)
            }
            Err(e) => {
                self.push_log(format!("handoff error: {e}"));
                self.note(format!("Handoff failed: {e}"));
                Err(e)
            }
        }
    }

    fn act_handoff(&mut self, from: &str, to: &str) {
        self.show_handoff = true;
        let _ = self.gate(from, to);
    }

    fn act_bump(&mut self) {
        let left = self.gate("photo", "vector");
        let right = self.gate("vector", "photo");
        let (Ok(left), Ok(right)) = (left, right) else {
            self.note("Bump blocked: a handoff check failed");
            return;
        };
        if !both_allowed(&left, &right) {
            self.hf_result = json!({"photo_to_vector": left, "vector_to_photo": right});
            self.note("Bump blocked until photo -> vector and vector -> photo are both allowed");
            self.push_log("bump blocked".into());
            return;
        }
        let args = json!({"project": self.project_path});
        match Self::app_dispatch("composite_bump", &args) {
            Ok(v) => {
                let rev = v.get("revision").and_then(Value::as_i64).unwrap_or(0);
                self.push_log(format!("bump rev={rev}"));
                self.act_open();
                self.note(format!("Revision is now {rev}"));
            }
            Err(e) => {
                self.push_log(format!("bump error: {e}"));
                self.note(format!("Bump failed: {e}"));
            }
        }
    }

    fn act_attach(&mut self) {
        if self.comp_path.trim().is_empty() {
            self.show_handoff = true;
            self.note("Set the companion file path in the handoff dock, then attach.");
            return;
        }
        let args = json!({
            "project": self.project_path,
            "path": self.comp_path,
            "kind": self.comp_kind,
        });
        match Self::app_dispatch("companion_attach", &args) {
            Ok(v) => {
                let pointer = json_str(&v, "pointer").to_string();
                self.push_log(format!("attach ok: {pointer}"));
                self.note(format!("Linked {} companion at {pointer}", self.comp_kind));
            }
            Err(e) => {
                self.push_log(format!("attach error: {e}"));
                self.note(format!("Attach failed: {e}"));
            }
        }
    }

    fn attach_kind(&mut self, kind: &str) {
        self.comp_kind = kind.to_string();
        self.show_handoff = true;
        self.act_attach();
    }

    fn act_refresh(&mut self) {
        self.status =
            Self::app_dispatch("status", &json!({})).unwrap_or_else(|e| json!({"error": e}));
        self.caps =
            Self::app_dispatch("adapter_caps", &json!({})).unwrap_or_else(|e| json!({"error": e}));
        self.skills =
            Self::app_dispatch("skills_list", &json!({})).unwrap_or_else(|e| json!({"error": e}));
        self.note("Refreshed status, adapters, and tasks");
        self.push_log("refresh".into());
    }

    fn select_task(&mut self, id: &str) {
        self.active_task = id.to_string();
        match Self::app_dispatch("skill_show", &json!({"id": id})) {
            Ok(v) => {
                let title = json_str(&v, "title").to_string();
                self.task_detail = v;
                self.note(format!("Task: {title}"));
            }
            Err(e) => {
                self.task_detail = Value::Null;
                self.note(format!("Task failed: {e}"));
            }
        }
    }

    fn run_task_action(&mut self) {
        match self.active_task.as_str() {
            "photo-vector-roundtrip" => {
                self.act_open();
                self.act_handoff("photo", "vector");
            }
            "safe-handoff-gate" => {
                let from = self.hf_from.clone();
                let to = self.hf_to.clone();
                self.act_handoff(&from, &to);
            }
            "companion-link" => self.act_attach(),
            "rescue-blocked" => {
                self.hf_unsaved = false;
                self.hf_unsupported = false;
                self.act_open();
                let _ = self.gate("photo", "vector");
                let _ = self.gate("vector", "photo");
            }
            "project-hygiene" => {
                self.act_open();
                self.act_list();
            }
            "studio-chat-recipe" => {
                self.show_chat = true;
                self.show_handoff = true;
                let caps = clip_chars(&self.caps.to_string(), 800);
                let gate = clip_chars(&self.hf_result.to_string(), 800);
                self.llm_system = format!(
                    "Caps: {caps}\nGate: {gate}\nThe gate decides. Chat never overrides allowed:false."
                );
                self.note("Chat dock open. System prompt filled from caps and the last gate.");
            }
            _ => self.note("Pick a task in the sidebar first"),
        }
    }

    fn act_models(&mut self) {
        let args = json!({"provider": self.llm_provider, "base_url": self.llm_base});
        match Self::app_dispatch("llm_models", &args) {
            Ok(v) => {
                self.llm_models = v
                    .get("models")
                    .and_then(Value::as_array)
                    .map(|a| {
                        a.iter()
                            .filter_map(Value::as_str)
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                self.note(format!("Models: {} found", self.llm_models.len()));
                self.push_log(format!("models: {}", self.llm_models.len()));
            }
            Err(e) => {
                self.push_log(format!("models error: {e}"));
                self.note(format!("Models failed: {e}"));
            }
        }
    }

    fn act_chat(&mut self) {
        let mut args = json!({
            "provider": self.llm_provider,
            "base_url": self.llm_base,
            "model": self.llm_model,
            "system": self.llm_system,
            "message": self.llm_message,
        });
        if !self.llm_key.trim().is_empty() {
            if let Some(obj) = args.as_object_mut() {
                obj.insert("api_key".into(), json!(self.llm_key));
            }
        }
        match Self::app_dispatch("llm_chat", &args) {
            Ok(v) => {
                self.llm_reply = json_str(&v, "reply").to_string();
                self.push_log("chat: reply ok".into());
                self.note("Chat reply received. The gate still decides.");
            }
            Err(e) => {
                self.llm_reply = format!("error: {e}");
                self.push_log(format!("chat error: {e}"));
                self.note(format!("Chat failed: {e}"));
            }
        }
    }

    fn act_ping(&mut self) {
        let start = std::time::Instant::now();
        let mut args = json!({
            "provider": self.llm_provider,
            "base_url": self.llm_base,
            "model": self.llm_model,
            "system": "Reply with exactly: ok",
            "message": "Ping",
        });
        if !self.llm_key.trim().is_empty() {
            if let Some(obj) = args.as_object_mut() {
                obj.insert("api_key".into(), json!(self.llm_key));
            }
        }
        match Self::app_dispatch("llm_chat", &args) {
            Ok(_) => {
                let ms = start.elapsed().as_millis();
                self.llm_status = format!("connected ({ms} ms)");
                self.push_log(format!("ping ok {ms}ms"));
            }
            Err(e) => {
                self.llm_status = format!("failed: {e}");
                self.push_log(format!("ping error: {e}"));
            }
        }
    }

    fn edit_copy(&mut self, ctx: &egui::Context) {
        self.clipboard.clone_from(&self.project_path);
        ctx.copy_text(self.clipboard.clone());
        self.note("Copied project path");
    }

    fn edit_cut(&mut self, ctx: &egui::Context) {
        self.edit_copy(ctx);
        self.project_path.clear();
        self.loaded = Value::Null;
        self.note("Cut project path. Folder on disk is unchanged.");
    }

    fn edit_paste(&mut self) {
        if self.clipboard.trim().is_empty() {
            self.note("Nothing copied yet. Copy a project path first.");
            return;
        }
        self.project_path.clone_from(&self.clipboard);
        self.note("Pasted project path. Open Project to load it.");
    }

    fn edit_select(&mut self, ctx: &egui::Context) {
        let rev = self
            .loaded
            .get("manifest")
            .and_then(|m| m.get("revision"))
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let text = format!("{} rev={rev}", self.project_path);
        self.clipboard.clone_from(&text);
        ctx.copy_text(text);
        self.note("Copied project path and revision");
    }

    fn run_cmd(&mut self, ctx: &egui::Context, id: &str) -> bool {
        if let Some(kind) = id.strip_prefix("insert.") {
            if COMPANION_KINDS.contains(&kind) {
                self.attach_kind(kind);
                return true;
            }
        }
        match id {
            "file.new" => self.act_new(),
            "file.open" | "file.save" | "modify.reconcile" | "cmd.validate" => self.act_open(),
            "file.export" => self.act_export(),
            "file.close" => self.act_close(),
            "file.quit" => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            "edit.undo" | "edit.redo" => {
                self.note(
                    "v1 has no global undo. PhotoCraft and VectorCraft keep their own history.",
                );
            }
            "edit.cut" => self.edit_cut(ctx),
            "edit.copy" => self.edit_copy(ctx),
            "edit.paste" => self.edit_paste(),
            "edit.select" => self.edit_select(ctx),
            "edit.prefs" => self.dialog = Some(Dialog::Preferences),
            "view.zoom_in" => self.zoom_by(ctx, 1.1),
            "view.zoom_out" => self.zoom_by(ctx, 1.0 / 1.1),
            "view.fit" | "view.actual" => ctx.set_zoom_factor(1.0),
            "view.lanes" | "win.lanes" => self.show_lanes = !self.show_lanes,
            "view.tasks" | "win.tasks" => self.show_tasks = !self.show_tasks,
            "view.dark" => {
                self.theme_mode = ThemeMode::Dark;
                self.apply_theme(ctx);
            }
            "view.light" => {
                self.theme_mode = ThemeMode::Light;
                self.apply_theme(ctx);
            }
            "view.system" => {
                self.theme_mode = ThemeMode::System;
                self.apply_theme(ctx);
            }
            "insert.attach" => self.act_attach(),
            "modify.bump" => self.act_bump(),
            "cmd.to_vector" => self.act_handoff("photo", "vector"),
            "cmd.to_photo" => self.act_handoff("vector", "photo"),
            "cmd.list" => self.act_list(),
            "cmd.refresh" => self.act_refresh(),
            "win.reset" => self.reset_layout(),
            "win.handoff" => self.show_handoff = !self.show_handoff,
            "win.adapters" => self.show_adapters = !self.show_adapters,
            "win.chat" => self.show_chat = !self.show_chat,
            "win.logs" => self.show_logs = !self.show_logs,
            "help.palette" => self.dialog = Some(Dialog::Palette),
            "help.keys" => self.dialog = Some(Dialog::Shortcuts),
            "help.getting" => self.dialog = Some(Dialog::Getting),
            "help.usage" => self.dialog = Some(Dialog::Usage),
            "help.tips" => self.dialog = Some(Dialog::Tips),
            "help.pitfalls" => self.dialog = Some(Dialog::Pitfalls),
            "help.planned" => self.dialog = Some(Dialog::Planned),
            "help.skills" => self.dialog = Some(Dialog::Skills),
            "help.docs" => self.dialog = Some(Dialog::Docs),
            "help.licenses" => self.dialog = Some(Dialog::Licenses),
            "help.about" => self.dialog = Some(Dialog::About),
            _ => return false,
        }
        true
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        let typing = ctx.egui_wants_keyboard_input();
        let keys = poll_keys(ctx);
        if keys.escape && self.dialog.is_some() {
            self.dialog = None;
            return;
        }
        if keys.palette {
            self.dialog = if self.dialog == Some(Dialog::Palette) {
                None
            } else {
                Some(Dialog::Palette)
            };
            return;
        }
        if keys.quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if keys.zoom_in {
            self.zoom_by(ctx, 1.1);
        }
        if keys.zoom_out {
            self.zoom_by(ctx, 1.0 / 1.1);
        }
        if keys.zoom_fit || keys.zoom_actual {
            ctx.set_zoom_factor(1.0);
        }
        if self.dialog.is_some() {
            return;
        }
        if keys.help {
            self.dialog = Some(Dialog::Shortcuts);
        }
        if keys.prefs && !typing {
            self.dialog = Some(Dialog::Preferences);
        }
        if keys.new_project {
            self.act_new();
        }
        if keys.open {
            self.act_open();
        }
        if keys.save {
            self.act_open();
        }
        if keys.close {
            self.act_close();
        }
        if keys.export && !typing {
            self.act_export();
        }
        if keys.undo {
            self.note("v1 has no global undo. PhotoCraft and VectorCraft keep their own history.");
        }
        if keys.redo {
            self.note("v1 has no global undo. PhotoCraft and VectorCraft keep their own history.");
        }
        if typing {
            return;
        }
        if keys.cut {
            self.edit_cut(ctx);
        }
        if keys.copy {
            self.edit_copy(ctx);
        }
        if keys.paste {
            self.edit_paste();
        }
        if keys.select_all {
            self.edit_select(ctx);
        }
    }

    fn language_menu(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc();
        let current = self.locale.trim().to_ascii_lowercase();
        if ui
            .selectable_label(current == "auto", tl!(loc, "Auto (system)"))
            .clicked()
            && current != "auto"
        {
            self.locale = "auto".to_string();
            ui.close();
        }
        for lang in Self::offered_locales() {
            let on = current == lang.code();
            if ui.selectable_label(on, lang.display_name()).clicked() && !on {
                self.locale = lang.code().to_string();
                ui.close();
            }
        }
        ui.separator();
        for lang in Lang::ALL {
            if Self::offered_locales().contains(&lang) {
                continue;
            }
            let on = current == lang.code();
            let label = format!("{} ({} fallback)", lang.display_name(), "English");
            if ui.selectable_label(on, label).clicked() && !on {
                self.locale = lang.code().to_string();
                ui.close();
            }
        }
    }

    fn file_menu(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc();
        let ctx = ui.ctx().clone();
        if menu_item(ui, &tl!(loc, "New Project (Ctrl+N)")) {
            self.run_cmd(&ctx, "file.new");
        }
        if menu_item(ui, &tl!(loc, "Open Project... (Ctrl+O)")) {
            self.run_cmd(&ctx, "file.open");
        }
        ui.menu_button(tl!(loc, "Open Recent"), |ui| {
            if self.recent.is_empty() {
                ui.label(tl!(loc, "(empty)"));
            } else {
                let paths = self.recent.clone();
                for path in paths {
                    if ui.button(&path).clicked() {
                        self.project_path = path;
                        self.act_open();
                        ui.close();
                    }
                }
                ui.separator();
                if menu_item(ui, &tl!(loc, "Clear Recent Files")) {
                    self.recent.clear();
                    self.note("Cleared recent projects");
                }
            }
        });
        ui.separator();
        if menu_item(ui, &tl!(loc, "Save (Ctrl+S)")) {
            self.run_cmd(&ctx, "file.save");
        }
        ui.add_enabled(false, egui::Button::new(tl!(loc, "Save As...")))
            .on_disabled_hover_text(tl!(
                loc,
                "The .studiocraft folder is the project. Copy that folder yourself."
            ));
        ui.separator();
        if menu_item(ui, &tl!(loc, "Export Composite Preview (Ctrl+E)")) {
            self.run_cmd(&ctx, "file.export");
        }
        ui.separator();
        if menu_item(ui, &tl!(loc, "Close Project (Ctrl+W)")) {
            self.run_cmd(&ctx, "file.close");
        }
        if menu_item(ui, &tl!(loc, "Quit (Ctrl+Q)")) {
            self.run_cmd(&ctx, "file.quit");
        }
    }

    fn edit_menu(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc();
        let ctx = ui.ctx().clone();
        if menu_item(ui, &tl!(loc, "Undo (Ctrl+Z)")) {
            self.run_cmd(&ctx, "edit.undo");
        }
        if menu_item(ui, &tl!(loc, "Redo (Ctrl+Y)")) {
            self.run_cmd(&ctx, "edit.redo");
        }
        ui.separator();
        if menu_item(ui, &tl!(loc, "Cut (Ctrl+X)")) {
            self.run_cmd(&ctx, "edit.cut");
        }
        if menu_item(ui, &tl!(loc, "Copy (Ctrl+C)")) {
            self.run_cmd(&ctx, "edit.copy");
        }
        if menu_item(ui, &tl!(loc, "Paste (Ctrl+V)")) {
            self.run_cmd(&ctx, "edit.paste");
        }
        if menu_item(ui, &tl!(loc, "Select All (Ctrl+A)")) {
            self.run_cmd(&ctx, "edit.select");
        }
        ui.separator();
        if menu_item(ui, &tl!(loc, "Preferences... (Ctrl+,)")) {
            self.run_cmd(&ctx, "edit.prefs");
        }
    }

    fn view_menu(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc();
        let ctx = ui.ctx().clone();
        if menu_item(ui, &tl!(loc, "Zoom In (Ctrl+=)")) {
            self.run_cmd(&ctx, "view.zoom_in");
        }
        if menu_item(ui, &tl!(loc, "Zoom Out (Ctrl+-)")) {
            self.run_cmd(&ctx, "view.zoom_out");
        }
        if menu_item(ui, &tl!(loc, "Fit to Window (Ctrl+0)")) {
            self.run_cmd(&ctx, "view.fit");
        }
        if menu_item(ui, &tl!(loc, "Reset Zoom (100%) (Ctrl+1)")) {
            self.run_cmd(&ctx, "view.actual");
        }
        ui.separator();
        ui.checkbox(&mut self.show_lanes, tl!(loc, "Stage Lanes"));
        ui.checkbox(&mut self.show_tasks, tl!(loc, "Tasks Sidebar"));
        ui.separator();
        ui.menu_button(tl!(loc, "Interface Theme"), |ui| {
            for (label, mode) in [
                (tl!(loc, "Dark"), ThemeMode::Dark),
                (tl!(loc, "Light"), ThemeMode::Light),
                (tl!(loc, "Use System Setting"), ThemeMode::System),
            ] {
                let current = self.theme_mode == mode;
                let text = if current {
                    format!("{label}  [on]")
                } else {
                    label.to_string()
                };
                if menu_item(ui, &text) {
                    self.theme_mode = mode;
                    let ctx = ui.ctx().clone();
                    self.apply_theme(&ctx);
                }
            }
            if self.theme_mode == ThemeMode::System {
                ui.label(tl!(
                    loc,
                    "System resolves to Dark in this build (HELP 6.3)."
                ));
            }
        });
    }

    fn insert_menu(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc();
        let ctx = ui.ctx().clone();
        if menu_item(ui, &tl!(loc, "Attach Companion...")) {
            self.run_cmd(&ctx, "insert.attach");
        }
        ui.separator();
        for kind in COMPANION_KINDS {
            if menu_item(ui, &tlf!(loc, "Link {kind} companion", "kind" => kind)) {
                self.attach_kind(kind);
            }
        }
    }

    fn modify_menu(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc();
        let ctx = ui.ctx().clone();
        if menu_item(ui, &tl!(loc, "Reconcile Manifest")) {
            self.run_cmd(&ctx, "modify.reconcile");
        }
        if menu_item(ui, &tl!(loc, "Bump Revision")) {
            self.run_cmd(&ctx, "modify.bump");
        }
    }

    fn commands_menu(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc();
        let ctx = ui.ctx().clone();
        if menu_item(ui, &tl!(loc, "Handoff to VectorCraft")) {
            self.run_cmd(&ctx, "cmd.to_vector");
        }
        if menu_item(ui, &tl!(loc, "Handoff to PhotoCraft")) {
            self.run_cmd(&ctx, "cmd.to_photo");
        }
        ui.separator();
        if menu_item(ui, &tl!(loc, "Validate Project")) {
            self.run_cmd(&ctx, "cmd.validate");
        }
        if menu_item(ui, &tl!(loc, "List Projects")) {
            self.run_cmd(&ctx, "cmd.list");
        }
        if menu_item(ui, &tl!(loc, "Refresh Engine Status")) {
            self.run_cmd(&ctx, "cmd.refresh");
        }
    }

    fn window_menu(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc();
        if menu_item(ui, &tl!(loc, "Reset Panel Layout")) {
            self.reset_layout();
        }
        ui.separator();
        ui.checkbox(&mut self.show_tasks, tl!(loc, "Tasks"));
        ui.checkbox(&mut self.show_lanes, tl!(loc, "Stage Lanes"));
        ui.checkbox(&mut self.show_handoff, tl!(loc, "Handoff Dock"));
        ui.checkbox(&mut self.show_adapters, tl!(loc, "Adapters"));
        ui.checkbox(&mut self.show_chat, tl!(loc, "Chat"));
        ui.checkbox(&mut self.show_logs, tl!(loc, "Logs"));
    }

    fn help_menu(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc();
        if menu_item(ui, &tl!(loc, "Command Palette... (Ctrl+K)")) {
            self.dialog = Some(Dialog::Palette);
        }
        if menu_item(ui, &tl!(loc, "Keyboard Shortcuts... (F1)")) {
            self.dialog = Some(Dialog::Shortcuts);
        }
        ui.separator();
        if menu_item(ui, &tl!(loc, "Getting Started...")) {
            self.dialog = Some(Dialog::Getting);
        }
        if menu_item(ui, &tl!(loc, "Usage (GUI, CLI & MCP)...")) {
            self.dialog = Some(Dialog::Usage);
        }
        if menu_item(ui, &tl!(loc, "Tips & Tricks...")) {
            self.dialog = Some(Dialog::Tips);
        }
        if menu_item(ui, &tl!(loc, "Common Pitfalls & Safety...")) {
            self.dialog = Some(Dialog::Pitfalls);
        }
        if menu_item(ui, &tl!(loc, "Planned Extensions...")) {
            self.dialog = Some(Dialog::Planned);
        }
        if menu_item(ui, &tl!(loc, "Bundled Skills...")) {
            self.dialog = Some(Dialog::Skills);
        }
        if menu_item(ui, &tl!(loc, "Project Files & Docs...")) {
            self.dialog = Some(Dialog::Docs);
        }
        ui.separator();
        if menu_item(ui, &tl!(loc, "Licenses & Notices...")) {
            self.dialog = Some(Dialog::Licenses);
        }
        if menu_item(ui, &tl!(loc, "About StudioCraft")) {
            self.dialog = Some(Dialog::About);
        }
    }

    fn tasks_panel(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc();
        ui.heading(tl!(loc, "Tasks"));
        ui.label(tl!(loc, "Studio jobs. Pick one, then run the gate."));
        let rows = task_rows(&self.skills);
        for (id, title) in rows {
            let on = self.active_task == id;
            if ui.selectable_label(on, title).clicked() {
                self.select_task(&id);
            }
        }
        if self.task_detail.get("id").is_some() {
            ui.separator();
            ui.label(egui::RichText::new(json_str(&self.task_detail, "title")).strong());
            let uses = json_str(&self.task_detail, "uses");
            if !uses.is_empty() {
                ui.label(uses);
            }
            if let Some(steps) = self.task_detail.get("steps").and_then(Value::as_array) {
                for step in steps {
                    if let Some(text) = step.as_str() {
                        ui.label(text);
                    }
                }
            }
            let safety = json_str(&self.task_detail, "safety");
            if !safety.is_empty() {
                ui.label(safety);
            }
            if ui.button(tl!(loc, "Run this task")).clicked() {
                self.run_task_action();
            }
        }
    }

    fn stage(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc();
        ui.heading(tl!(loc, "Project stage"));
        ui.label(tl!(loc, "One folder. PhotoCraft writes painting/. VectorCraft writes vectors/. This window checks the handoff and links companions. It does not paint or flatten."));
        ui.separator();
        ui.label(tl!(loc, "New project path"));
        ui.text_edit_singleline(&mut self.new_path);
        ui.label(tl!(loc, "Project name"));
        ui.text_edit_singleline(&mut self.new_name);
        if ui.button(tl!(loc, "Create project")).clicked() {
            self.act_new();
        }
        ui.label(tl!(loc, "Open path"));
        ui.text_edit_singleline(&mut self.project_path);
        ui.horizontal(|ui| {
            if ui.button(tl!(loc, "Open")).clicked() {
                self.act_open();
            }
            if ui.button(tl!(loc, "Reload")).clicked() {
                self.act_open();
            }
            if ui.button(tl!(loc, "Close")).clicked() {
                self.act_close();
            }
        });
        if let Some(manifest) = self.loaded.get("manifest").cloned() {
            let name = json_str(&manifest, "project");
            let rev = manifest
                .get("revision")
                .and_then(Value::as_i64)
                .unwrap_or(0);
            let contract = json_str(&manifest, "contract");
            ui.separator();
            ui.heading(name);
            ui.label(format!("revision {rev}"));
            ui.label(format!("contract {contract}"));
        }
        if self.show_lanes {
            ui.separator();
            let photo = engine_status(&self.status, "photo");
            let vector = engine_status(&self.status, "vector");
            let light = engine_status(&self.status, "light");
            ui.columns(3, |cols| {
                cols[0].group(|ui| {
                    ui.label(egui::RichText::new(tl!(loc, "Painting")).strong());
                    ui.label(format!("PhotoCraft engine: {photo}"));
                    ui.label(tl!(loc, "Native raster layers live in painting/."));
                });
                cols[1].group(|ui| {
                    ui.label(egui::RichText::new(tl!(loc, "Vectors")).strong());
                    ui.label(format!("VectorCraft engine: {vector}"));
                    ui.label(tl!(loc, "Id-stable objects live in vectors/."));
                });
                cols[2].group(|ui| {
                    ui.label(egui::RichText::new(tl!(loc, "Composite")).strong());
                    ui.label(format!("LightCraft engine: {light}"));
                    ui.label(tl!(
                        loc,
                        "composite.png is a preview for companions, not the document."
                    ));
                });
            });
        }
        if !self.hf_result.is_null() {
            ui.separator();
            ui.label(tl!(loc, "Last handoff"));
            self.show_gate(ui, &self.hf_result.clone());
        }
        ui.separator();
        ui.label(tl!(loc, "Scan root"));
        ui.text_edit_singleline(&mut self.scan_root);
        if ui.button(tl!(loc, "List projects")).clicked() {
            self.act_list();
        }
        if let Some(projects) = self
            .last_list
            .get("projects")
            .and_then(Value::as_array)
            .cloned()
        {
            for project in projects {
                let path = json_str(&project, "path").to_string();
                let name = json_str(&project, "project");
                let rev = project.get("revision").and_then(Value::as_i64).unwrap_or(0);
                if path.is_empty() {
                    continue;
                }
                if ui.button(format!("{name}  rev {rev}  {path}")).clicked() {
                    self.project_path.clone_from(&path);
                    self.act_open();
                }
            }
        }
    }

    fn show_gate(&self, ui: &mut egui::Ui, v: &Value) {
        let loc = self.loc();
        if let Some(flag) = v.get("allowed").and_then(Value::as_bool) {
            ui.label(format!("allowed: {flag}"));
        }
        let reason = json_str(v, "reason");
        if !reason.is_empty() {
            ui.label(reason);
        }
        for (key, label) in [
            ("photo_to_vector", "photo -> vector"),
            ("vector_to_photo", "vector -> photo"),
        ] {
            if let Some(child) = v.get(key) {
                let flag = is_allowed(child);
                ui.label(format!("{label}: allowed={flag}"));
            }
        }
        ui.collapsing(tl!(loc, "Gate JSON"), |ui| {
            let text = serde_json::to_string_pretty(v).unwrap_or_else(|_| v.to_string());
            ui.code(text);
        });
    }

    fn inspector(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc();
        egui::ScrollArea::vertical().show(ui, |ui| {
            if self.show_handoff {
                ui.heading(tl!(loc, "Handoff"));
                ui.label(tl!(loc, "Block instead of flattening."));
                ui.label(tl!(loc, "From"));
                ui.text_edit_singleline(&mut self.hf_from);
                ui.label(tl!(loc, "To"));
                ui.text_edit_singleline(&mut self.hf_to);
                ui.checkbox(&mut self.hf_unsaved, tl!(loc, "unsaved"));
                ui.checkbox(&mut self.hf_unsupported, tl!(loc, "unsupported"));
                if ui.button(tl!(loc, "Check handoff")).clicked() {
                    let from = self.hf_from.clone();
                    let to = self.hf_to.clone();
                    self.act_handoff(&from, &to);
                }
                ui.separator();
                ui.label(tl!(loc, "Companion file"));
                ui.text_edit_singleline(&mut self.comp_path);
                ui.label(tl!(loc, "Kind"));
                egui::ComboBox::from_id_salt("kind")
                    .selected_text(&self.comp_kind)
                    .show_ui(ui, |ui| {
                        for kind in COMPANION_KINDS {
                            ui.selectable_value(&mut self.comp_kind, (*kind).to_string(), *kind);
                        }
                    });
                if ui.button(tl!(loc, "Attach companion")).clicked() {
                    self.act_attach();
                }
                ui.separator();
            }
            if self.show_adapters {
                ui.heading(tl!(loc, "Adapters"));
                ui.label(tl!(loc, "Missing engine stays down. Nothing is faked."));
                for key in ["photo", "vector", "light"] {
                    ui.label(format!("{key}: {}", engine_status(&self.status, key)));
                }
                if let Some(arr) = self.caps.get("editable").and_then(Value::as_array) {
                    for item in arr {
                        let label = json_str(item, "label");
                        let writes = json_str(item, "writes");
                        ui.label(format!("{label}: {writes}"));
                    }
                }
                if let Some(arr) = self.caps.get("preview").and_then(Value::as_array) {
                    for item in arr {
                        let label = json_str(item, "label");
                        ui.label(format!("{label}: preview-linked"));
                    }
                }
                if ui.button(tl!(loc, "Refresh engines")).clicked() {
                    self.act_refresh();
                }
                ui.separator();
            }
            if self.show_chat {
                ui.heading(tl!(loc, "Chat"));
                ui.label(tl!(loc, "Local-first. Keys stay in memory."));
                self.llm_form(ui);
                if ui.button(tl!(loc, "Send")).clicked() {
                    self.act_chat();
                }
                if !self.llm_reply.is_empty() {
                    ui.separator();
                    ui.label(tl!(loc, "Reply"));
                    ui.code(&self.llm_reply);
                }
            }
        });
    }

    fn llm_form(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc();
        ui.label(tl!(loc, "Provider"));
        let before = self.llm_provider.clone();
        egui::ComboBox::from_id_salt("provider")
            .selected_text(&self.llm_provider)
            .show_ui(ui, |ui| {
                for provider in ["ollama", "lmstudio", "openai", "anthropic", "custom"] {
                    ui.selectable_value(&mut self.llm_provider, provider.to_string(), provider);
                }
            });
        if self.llm_provider != before && self.llm_provider != "custom" {
            let (base, model) = provider_defaults(&self.llm_provider);
            self.llm_base = base.to_string();
            self.llm_model = model.to_string();
            self.llm_models.clear();
            self.llm_status.clear();
        }
        ui.label(tl!(loc, "Base URL"));
        ui.text_edit_singleline(&mut self.llm_base);
        ui.label(tl!(loc, "Model"));
        ui.text_edit_singleline(&mut self.llm_model);
        ui.horizontal(|ui| {
            if ui.button(tl!(loc, "Load models")).clicked() {
                self.act_models();
            }
            if ui.button(tl!(loc, "Test connection (Ping)")).clicked() {
                self.act_ping();
            }
        });
        if !self.llm_status.is_empty() {
            let ok = self.llm_status.starts_with("connected");
            let pill = if ok {
                format!("[ok] {}", self.llm_status)
            } else {
                format!("[down] {}", self.llm_status)
            };
            ui.label(pill);
        }
        if !self.llm_models.is_empty() {
            let mut pick = self.llm_model.clone();
            egui::ComboBox::from_id_salt("model")
                .selected_text(&self.llm_model)
                .show_ui(ui, |ui| {
                    for model in &self.llm_models {
                        ui.selectable_value(&mut pick, model.clone(), model);
                    }
                });
            self.llm_model = pick;
        }
        ui.label(tl!(loc, "API key (memory only)"));
        ui.text_edit_singleline(&mut self.llm_key);
        ui.label(tl!(loc, "System"));
        ui.text_edit_multiline(&mut self.llm_system);
        ui.label(tl!(loc, "Message"));
        ui.text_edit_multiline(&mut self.llm_message);
    }

    fn logs_body(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc();
        if ui.button(tl!(loc, "Clear")).clicked() {
            self.log.clear();
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for line in &self.log {
                ui.label(line);
            }
        });
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(which) = self.dialog else {
            return;
        };
        let loc = self.loc();
        let mut open = true;
        match which {
            Dialog::Palette => {
                egui::Window::new(tl!(loc, "Command Palette"))
                    .open(&mut open)
                    .collapsible(false)
                    .default_width(480.0)
                    .show(ctx, |ui| self.palette(ui));
            }
            Dialog::Shortcuts => {
                egui::Window::new("Keyboard Shortcuts")
                    .open(&mut open)
                    .collapsible(false)
                    .default_width(460.0)
                    .show(ctx, |ui| self.shortcuts(ui));
            }
            Dialog::Getting => {
                egui::Window::new("Getting Started")
                    .open(&mut open)
                    .collapsible(false)
                    .default_width(560.0)
                    .show(ctx, |ui| self.help_getting(ui));
            }
            Dialog::Usage => {
                egui::Window::new("Usage (GUI, CLI & MCP)")
                    .open(&mut open)
                    .collapsible(false)
                    .default_width(600.0)
                    .show(ctx, |ui| self.help_usage(ui));
            }
            Dialog::Tips => {
                egui::Window::new("Tips & Tricks")
                    .open(&mut open)
                    .collapsible(false)
                    .default_width(560.0)
                    .show(ctx, |ui| self.help_tips(ui));
            }
            Dialog::Pitfalls => {
                egui::Window::new("Common Pitfalls & Safety")
                    .open(&mut open)
                    .collapsible(false)
                    .default_width(560.0)
                    .show(ctx, |ui| self.help_pitfalls(ui));
            }
            Dialog::Planned => {
                egui::Window::new("Planned Extensions")
                    .open(&mut open)
                    .collapsible(false)
                    .default_width(560.0)
                    .show(ctx, |ui| self.help_planned(ui));
            }
            Dialog::Skills => {
                egui::Window::new("Bundled Skills")
                    .open(&mut open)
                    .collapsible(false)
                    .default_width(560.0)
                    .show(ctx, |ui| self.help_skills(ui));
            }
            Dialog::Docs => {
                egui::Window::new("Project Files & Docs")
                    .open(&mut open)
                    .collapsible(false)
                    .default_width(560.0)
                    .show(ctx, |ui| self.docs(ui));
            }
            Dialog::Licenses => {
                egui::Window::new("Licenses & Notices")
                    .open(&mut open)
                    .collapsible(false)
                    .default_width(460.0)
                    .show(ctx, |ui| self.licenses(ui));
            }
            Dialog::About => {
                egui::Window::new("About StudioCraft")
                    .open(&mut open)
                    .collapsible(false)
                    .default_width(420.0)
                    .show(ctx, |ui| self.about(ui));
            }
            Dialog::Preferences => {
                egui::Window::new(tl!(loc, "Preferences"))
                    .open(&mut open)
                    .collapsible(false)
                    .default_width(480.0)
                    .show(ctx, |ui| {
                        ui.label(tl!(
                            loc,
                            "LLM settings stay in memory. They are not written to the project."
                        ));
                        self.llm_form(ui);
                    });
            }
        }
        if !open {
            self.dialog = None;
        }
    }

    fn palette(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc();
        ui.label(tl!(loc, "Search"));
        ui.text_edit_singleline(&mut self.palette_query);
        ui.separator();
        let query = self.palette_query.to_lowercase();
        let ctx = ui.ctx().clone();
        egui::ScrollArea::vertical()
            .max_height(360.0)
            .show(ui, |ui| {
                for cmd in CMDS {
                    let hay = format!("{} {}", cmd.menu, cmd.label).to_lowercase();
                    if !query.is_empty() && !hay.contains(&query) {
                        continue;
                    }
                    let menu = i18n::t(loc, cmd.menu);
                    let label = i18n::t(loc, cmd.label);
                    if ui.button(format!("{menu}: {label}")).clicked() {
                        let id = cmd.id;
                        let keep = id.starts_with("help.") || id == "edit.prefs";
                        self.run_cmd(&ctx, id);
                        if !keep {
                            self.dialog = None;
                        }
                    }
                }
            });
    }

    fn shortcuts(&self, ui: &mut egui::Ui) {
        let loc = self.loc();
        for key in [
            "Ctrl+N  New project",
            "Ctrl+O  Open project",
            "Ctrl+S  Reload manifest (natives save in PhotoCraft and VectorCraft)",
            "Ctrl+W  Close project",
            "Ctrl+Q  Quit",
            "Ctrl+E  Composite preview path (does not flatten)",
            "Ctrl+Z / Ctrl+Y  Undo and redo are not in v1",
            "Ctrl+X / Ctrl+C / Ctrl+V  Cut, copy, and paste the project path",
            "Ctrl+A  Copy path and revision",
            "Ctrl+,  Preferences",
            "Ctrl+= / Ctrl+-  Zoom",
            "Ctrl+0 / Ctrl+1  Reset zoom",
            "Ctrl+Wheel  Zoom",
            "Ctrl+K or Ctrl+Shift+P  Command palette",
            "F1  This list",
        ] {
            ui.label(i18n::t(loc, key));
        }
    }

    fn help_getting(&self, ui: &mut egui::Ui) {
        let loc = self.loc();
        ui.label(tl!(
            loc,
            "1. status: check the engine probes (down = not installed, never faked)."
        ));
        ui.label(tl!(loc, "2. Create D:/tmp/demo.studiocraft, then Open it."));
        ui.label(tl!(
            loc,
            "3. Edit natives in PhotoCraft (painting/) or VectorCraft (vectors/)."
        ));
        ui.label(tl!(
            loc,
            "4. Handoff dock: photo -> vector must read allowed: true."
        ));
        ui.label(tl!(loc, "5. Export shows the composite.png preview path. Bump revision only when both directions are green."));
        ui.separator();
        ui.label(tl!(
            loc,
            "Full text: HELP.md section 1 (ships with the installer)."
        ));
    }

    fn help_usage(&self, ui: &mut egui::Ui) {
        let loc = self.loc();
        ui.label(tl!(loc, "GUI: File (new/open/recent/save/export/close), View (zoom, lanes, theme), Insert (companions), Modify (reconcile/bump), Commands (handoffs, validate, list, refresh), Window (panels), Help (this suite)."));
        ui.separator();
        ui.label(tl!(loc, "CLI: status, caps, skills, init, open, list, handoff-check, companion-attach, composite-bump, llm-chat, llm-models, tools, mcp. Pass --json for scripts."));
        ui.separator();
        ui.label(tl!(loc, "MCP: studiocraft-cli mcp, then initialize -> tools/list (12 tools) -> tools/call (studio.handoff_check). stdout is pure JSON-RPC; stderr holds diagnostics."));
        ui.separator();
        ui.label(tl!(loc, "Full text: HELP.md section 3."));
    }

    fn help_tips(&self, ui: &mut egui::Ui) {
        let loc = self.loc();
        ui.label(tl!(
            loc,
            "Open first every session. Keep outputs outside painting/ and vectors/."
        ));
        ui.label(tl!(
            loc,
            "Read allowed:false as a fix list: unsaved, unsupported, companion-target."
        ));
        ui.label(tl!(
            loc,
            "Rescue: open, clear flags, re-check both directions, then bump."
        ));
        ui.label(tl!(loc, "Chat recipe: caps + last gate JSON into System, question into Message. The gate decides."));
        ui.label(tl!(loc, "Ctrl+K finds every command. Ctrl+Wheel zooms. Local 27B models need patience (chat 150s)."));
        ui.separator();
        ui.label(tl!(loc, "Full text: HELP.md section 4."));
    }

    fn help_pitfalls(&self, ui: &mut egui::Ui) {
        let loc = self.loc();
        ui.label(tl!(
            loc,
            "Unsaved / from==to / unsupported / companion-target all block by design."
        ));
        ui.label(tl!(
            loc,
            "Export never flattens: composite.png is a preview, natives are the document."
        ));
        ui.label(tl!(
            loc,
            "v1 has no global undo; Cut/Copy/Paste move the project path text only."
        ));
        ui.label(tl!(loc, "Keys stay in memory/env, never in the manifest or ui.json. Anthropic has no list endpoint: type the model id."));
        ui.separator();
        ui.label(tl!(loc, "Full text: HELP.md section 5."));
    }

    fn help_planned(&self, ui: &mut egui::Ui) {
        let loc = self.loc();
        ui.label(tl!(
            loc,
            "1. Photo<->Vector fidelity passes against live engines."
        ));
        ui.label(tl!(
            loc,
            "2. OS credential vault for LLM keys (memory/env only today)."
        ));
        ui.label(tl!(
            loc,
            "3. System-theme OS query (resolves to Dark in this build)."
        ));
        ui.label(tl!(loc, "4. Zoom persistence (session-only today)."));
        ui.label(tl!(
            loc,
            "5. Real 4MP composite writer (manifest-level today)."
        ));
        ui.label(tl!(
            loc,
            "6. Companion kinds promoted one per release with gate tests."
        ));
        ui.label(tl!(
            loc,
            "7. egui_kittest golden snapshots (shell checks exist today)."
        ));
        ui.separator();
        ui.label(tl!(
            loc,
            "Full text: HELP.md section 6. Not listed here = not planned."
        ));
    }

    fn help_skills(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc();
        ui.label(tl!(
            loc,
            "Six recipes, identical over CLI, MCP, and this sidebar:"
        ));
        let rows = task_rows(&self.skills);
        for (id, title) in rows {
            if ui.selectable_label(self.active_task == id, title).clicked() {
                self.select_task(&id);
            }
        }
        ui.separator();
        ui.label(tl!(loc, "Full text: HELP.md section 7, docs/SKILLS.md."));
    }

    fn docs(&self, ui: &mut egui::Ui) {
        let loc = self.loc();
        ui.label(tl!(
            loc,
            "StudioCraft keeps one project folder and the handoff gate."
        ));
        ui.label(tl!(
            loc,
            "PhotoCraft writes painting/. VectorCraft writes vectors/."
        ));
        ui.separator();
        for line in [
            tl!(loc, "docs/PRD.md  what the host is for"),
            tl!(loc, "docs/CONTRACT.md  folder layout and block rules"),
            tl!(loc, "docs/SKILLS.md  the six tasks"),
            tl!(
                loc,
                "docs/WORKFLOWS.md  round-trip, blocked, companion, chat"
            ),
            tl!(loc, "docs/TOOLS.md  CLI and MCP names"),
            tl!(loc, "docs/UI_PARITY.md  menu, sidebar, and dispatch"),
        ] {
            ui.label(i18n::t(loc, &line));
        }
        ui.separator();
        ui.label(tl!(loc, "HELP.md (root, ships with the installer)"));
        egui::ScrollArea::vertical()
            .max_height(220.0)
            .show(ui, |ui| {
                ui.code(include_str!("../../../HELP.md"));
            });
        ui.separator();
        ui.label(tl!(loc, "Contract"));
        egui::ScrollArea::vertical()
            .max_height(220.0)
            .show(ui, |ui| {
                ui.code(include_str!("../../../docs/CONTRACT.md"));
            });
    }

    fn licenses(&self, ui: &mut egui::Ui) {
        let loc = self.loc();
        ui.label(tl!(loc, "StudioCraft is MIT OR Apache-2.0."));
        ui.label(tl!(
            loc,
            "The window is eframe and egui. Manifests are serde_json."
        ));
        ui.label(tl!(
            loc,
            "Those crate notices ship with their crates.io copies."
        ));
        ui.separator();
        ui.label(tl!(
            loc,
            "The host calls dispatch in-process and opens no port."
        ));
        ui.label(tl!(
            loc,
            "Companion attach writes a pointer JSON file. It does not copy the companion bytes."
        ));
    }

    fn about(&self, ui: &mut egui::Ui) {
        let loc = self.loc();
        let version = json_str(&self.status, "version");
        let contract = json_str(&self.status, "contract");
        ui.heading(tl!(loc, "StudioCraft"));
        ui.label(format!("version {version}"));
        ui.label(format!("contract {contract}"));
        ui.separator();
        ui.label(tl!(
            loc,
            "Shared project host for PhotoCraft and VectorCraft."
        ));
        ui.label(tl!(
            loc,
            "This window checks handoffs, links companions, and lists tasks."
        ));
        ui.label(tl!(
            loc,
            "It does not paint, draw, or flatten a project into one file."
        ));
    }
}

impl eframe::App for StudioApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_keys(&ctx);
        handle_zoom(&ctx);

        let mut titles: Vec<egui::Response> = Vec::new();
        let loc = self.loc();
        egui::Panel::top("top_menubar").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                let file = ui.menu_button(tl!(loc, "File"), |ui| self.file_menu(ui));
                titles.push(file.response);
                let edit = ui.menu_button(tl!(loc, "Edit"), |ui| self.edit_menu(ui));
                titles.push(edit.response);
                let view = ui.menu_button(tl!(loc, "View"), |ui| self.view_menu(ui));
                titles.push(view.response);
                let insert = ui.menu_button(tl!(loc, "Insert"), |ui| self.insert_menu(ui));
                titles.push(insert.response);
                let modify = ui.menu_button(tl!(loc, "Modify"), |ui| self.modify_menu(ui));
                titles.push(modify.response);
                let commands = ui.menu_button(tl!(loc, "Commands"), |ui| self.commands_menu(ui));
                titles.push(commands.response);
                let window = ui.menu_button(tl!(loc, "Window"), |ui| self.window_menu(ui));
                titles.push(window.response);
                let help = ui.menu_button(tl!(loc, "Help"), |ui| self.help_menu(ui));
                titles.push(help.response);
                let language = ui.menu_button(tl!(loc, "Language"), |ui| self.language_menu(ui));
                titles.push(language.response);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(tl!(loc, "Safe Rust"));
                    ui.label(json_str(&self.status, "version"));
                    if zoom_pill(ui) {
                        ui.ctx().set_zoom_factor(1.0);
                    }
                    let mut mode = self.theme_mode;
                    if theme_toggle_button(ui, &mut mode) {
                        self.theme_mode = mode;
                        let ctx = ui.ctx().clone();
                        self.apply_theme(&ctx);
                    }
                    ui.label(self.theme_label());
                });
            });
        });
        switch_on_hover(&ctx, &titles);

        egui::Panel::bottom("statusbar").show(ui, |ui| {
            let loc = self.loc();
            ui.horizontal(|ui| {
                ui.label(&self.status_line);
                ui.separator();
                ui.label(tln!(
                    loc,
                    "{n} log line",
                    "{n} log lines",
                    self.log.len() as i64
                ));
            });
        });
        if self.show_logs {
            egui::Panel::bottom("logs")
                .resizable(true)
                .default_size(140.0)
                .show(ui, |ui| self.logs_body(ui));
        }
        if self.show_tasks {
            egui::Panel::left("tasks")
                .resizable(true)
                .default_size(300.0)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.tasks_panel(ui));
                });
        }
        if self.show_handoff || self.show_adapters || self.show_chat {
            egui::Panel::right("inspector")
                .resizable(true)
                .default_size(320.0)
                .show(ui, |ui| self.inspector(ui));
        }
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| self.stage(ui));
        });
        self.dialogs(&ctx);
    }
}

/// Headless parity + workstation shell checks (no window).
pub fn run_smoke_checks() -> Result<Vec<String>, String> {
    let mut lines: Vec<String> = Vec::new();
    shell_check()?;
    lines.push("menus: File Edit View Insert Modify Commands Window Help".into());
    lines.push("help: 11 items (palette, shortcuts, getting, usage, tips, pitfalls, planned, skills, docs, licenses, about)".into());
    lines.push("tasks: sidebar matches skills".into());

    let status = dispatch("status", &json!({})).map_err(|e| e.to_string())?;
    if status
        .get("success")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        lines.push("status: ok".into());
    } else {
        return Err("status missing success".into());
    }
    let via_app = StudioApp::app_dispatch("status", &json!({}))?;
    if via_app.get("version") == status.get("version") {
        lines.push("parity: app_dispatch == core dispatch".into());
    } else {
        return Err("parity mismatch".into());
    }
    let caps = dispatch("adapter_caps", &json!({})).map_err(|e| e.to_string())?;
    let n = caps
        .get("editable")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    if n == 2 {
        lines.push("caps: photo+vector editable".into());
    } else {
        return Err("caps editable != 2".into());
    }
    let gate = dispatch(
        "handoff_check",
        &json!({"project": "D:/tmp/smoke", "from": "photo", "to": "vector"}),
    )
    .map_err(|e| e.to_string())?;
    if is_allowed(&gate) {
        lines.push("handoff: photo->vector allowed".into());
    } else {
        return Err("handoff photo->vector should allow".into());
    }
    let skills = dispatch("skills_list", &json!({})).map_err(|e| e.to_string())?;
    if skills.get("count").and_then(Value::as_i64).unwrap_or(0) >= 6 {
        lines.push("skills: 6 registered".into());
    } else {
        return Err("skills < 6".into());
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A locale is offered only when the fonts draw its script. This is the
    /// standard's rule made executable.
    #[test]
    fn every_offered_locale_has_a_font() {
        let ctx = egui::Context::default();
        craft_fonts::install(&ctx);
        let mut out = ctx.run_ui(Default::default(), |_ctx| {});
        out.textures_delta.clear();
        for lang in StudioApp::offered_locales() {
            let sample = match lang {
                Lang::En | Lang::De | Lang::Fr | Lang::Es => "Aaß€",
                Lang::Ja => "漢字かな",
                Lang::Ko => "한글",
                Lang::Zh => "漢字中文",
            };
            let font = egui::FontId::proportional(16.0);
            let ok = ctx.fonts_mut(|fonts| fonts.has_glyphs(&font, sample));
            assert!(
                ok,
                "{lang:?} is offered but the fonts have no glyph for {sample:?}"
            );
        }
    }

    #[test]
    fn app_dispatch_matches_core_dispatch() {
        let args = json!({});
        let a = StudioApp::app_dispatch("status", &args).unwrap_or_default();
        let b = dispatch("status", &args).unwrap_or_default();
        assert_eq!(a["version"], b["version"]);
        assert_eq!(a["contract"], b["contract"]);
    }

    #[test]
    fn menus_follow_craft_standard() {
        assert_eq!(
            MENU_TITLES,
            ["File", "Edit", "View", "Insert", "Modify", "Commands", "Window", "Help"]
        );
        let err = shell_check().err().unwrap_or_default();
        assert!(err.is_empty(), "{err}");
    }

    #[test]
    fn task_sidebar_matches_skill_registry() {
        let err = shell_check().err().unwrap_or_default();
        assert!(err.is_empty(), "{err}");
    }

    #[test]
    fn bump_requires_both_directions() {
        let allow = json!({"allowed": true});
        let block = json!({"allowed": false, "reason": "blocked"});
        assert!(both_allowed(&allow, &allow));
        assert!(!both_allowed(&allow, &block));
        assert!(!both_allowed(&block, &allow));
    }

    /// Every non-ASCII character the source draws must exist in the installed
    /// font set. This replaces the old allowlist, which existed because no
    /// system font was installed and any glyph outside a short list was tofu.
    /// Now the font decides: a character it cannot draw is still a defect.
    #[test]
    fn source_glyphs_are_drawable() {
        let ctx = egui::Context::default();
        craft_fonts::install(&ctx);
        let mut out = ctx.run_ui(Default::default(), |_ctx| {});
        out.textures_delta.clear();
        let src = include_str!("app.rs");
        let font = egui::FontId::proportional(16.0);
        let missing = ctx.fonts_mut(|fonts| {
            let mut missing: Vec<char> = Vec::new();
            for ch in src.chars() {
                if ch.is_ascii() || ch.is_control() {
                    continue;
                }
                if !fonts.has_glyph(&font, ch) && !missing.contains(&ch) {
                    missing.push(ch);
                }
            }
            missing
        });
        assert!(
            missing.is_empty(),
            "characters the fonts cannot draw: {missing:?}"
        );
    }
}
