#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod art;
mod format;
#[cfg(not(target_arch = "wasm32"))]
mod jobs;
#[cfg(target_arch = "wasm32")]
#[path = "web_jobs.rs"]
mod jobs;
#[cfg(not(target_arch = "wasm32"))]
use cpui::{FileDialog, Window};
#[cfg(target_arch = "wasm32")]
use jobs as engine;
mod view;
use cpui::{App, Bitmap, Color, IconName as I, Theme, Ui};
use engine::{Status, Summary};
use jobs::{Queue, display, label, problem, size};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
fn c(n: u32) -> Color {
    Color::hex(n)
}
fn theme(dark: bool) -> Theme {
    let mut t = if dark { Theme::dark() } else { Theme::light() };
    let (bg, surface, fg, muted, line, soft) = if dark {
        (0x19191c, 0x222226, 0xf8f6f3, 0xb2b0b7, 0x39393e, 0x303035)
    } else {
        (0xf8f8f7, 0xffffff, 0x202025, 0x706f77, 0xe6e5e3, 0xf2f2f1)
    };
    t.background = c(bg);
    t.surface = c(surface);
    t.foreground = c(fg);
    t.border = c(line);
    t.muted = c(soft);
    t.muted_foreground = c(muted);
    t.accent = c(0xe4472e);
    t.accent_hover = c(0xd43b24);
    t.accent_active = c(0xba311e);
    t.accent_foreground = c(0xffffff);
    t.ring = t.accent;
    t.radius = 9.;
    t.control_height = 36.;
    t.control_height_lg = 44.;
    t.font_size = 14.;
    t.font_size_sm = 12.;
    t.success = if dark { c(0x68d4a7) } else { c(0x138158) };
    t
}
struct Studio {
    q: Queue,
    logo: Bitmap,
    hero: Bitmap,
    dark: bool,
    sample: u8,
    #[cfg(not(target_arch = "wasm32"))]
    confirm: bool,
    #[cfg(not(target_arch = "wasm32"))]
    leaving: bool,
}
impl Studio {
    fn new() -> Self {
        Self {
            q: Queue::default(),
            logo: Bitmap::from_png(include_bytes!("../../assets/icons/icon.png"))
                .expect("application logo"),
            hero: Bitmap::from_png(include_bytes!("../../assets/cover.png"))
                .expect("format artwork"),
            dark: false,
            sample: 0,
            #[cfg(not(target_arch = "wasm32"))]
            confirm: false,
            #[cfg(not(target_arch = "wasm32"))]
            leaving: false,
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn pick(ui: &mut Ui, folder: bool) {
        ui.show_file_dialog(
            "add",
            if folder {
                FileDialog::open_folder()
            } else {
                FileDialog::open_files().filter("字体文件", &["ttf", "otf", "woff2"])
            },
        )
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn events(&mut self, ui: &mut Ui) {
        self.q.tick();
        if self.leaving && !self.q.running() {
            ui.close_window();
            return;
        }
        if std::mem::take(&mut self.confirm) && self.q.running() {
            ui.open_dialog("quit")
        }
        if ["settings", "quit", "about"]
            .iter()
            .any(|k| ui.is_dialog_open(*k))
        {
            return;
        }
        if self.q.busy() {
            return;
        }
        for id in ["add", "output"] {
            if matches!(
                ui.file_dialog_outcome(id),
                Some(cpui::FileDialogOutcome::Unavailable)
            ) {
                self.q.notice = "无法打开系统对话框，可直接拖入文件".into()
            }
        }
        if let Some([p]) = ui.file_dialog_result("output") {
            self.q.options.output_dir = Some(p.clone());
            self.q.rescan();
            return;
        }
        let incoming = ui
            .file_dialog_result("add")
            .unwrap_or_else(|| ui.dropped_files());
        if !incoming.is_empty() {
            self.q.add(incoming.to_vec());
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn open(p: &Path) -> std::io::Result<()> {
        #[cfg(windows)]
        let app = "explorer.exe";
        #[cfg(target_os = "macos")]
        let app = "open";
        #[cfg(not(any(windows, target_os = "macos")))]
        let app = "xdg-open";
        std::process::Command::new(app)
            .arg(display(p))
            .spawn()
            .map(|_| ())
    }
}
#[cfg(target_arch = "wasm32")]
impl Studio {
    fn pick(_: &mut Ui, folder: bool) {
        jobs::pick(folder);
    }
    fn events(&mut self, ui: &mut Ui) {
        self.q.tick(ui);
    }
}

impl App for Studio {
    #[cfg(not(target_arch = "wasm32"))]
    fn close_requested(&mut self, _: Window) -> bool {
        self.confirm = self.q.running();
        !self.confirm
    }
    fn ui(&mut self, ui: &mut Ui) {
        self.events(ui);
        let t = theme(self.dark);
        ui.with_theme(t, |ui| {
            ui.column().fill().bg(t.background).children(|ui| {
                self.header(ui);
                if !self.q.notice.is_empty() {
                    ui.row()
                        .w_fill()
                        .h(38)
                        .px(24)
                        .bg(t.muted)
                        .gap(10)
                        .items_center()
                        .children(|ui| {
                            ui.icon(I::Info);
                            ui.text(&self.q.notice)
                                .text_size(13)
                                .w_fill()
                                .truncate()
                                .tooltip(&self.q.notice);
                            if tool(ui, I::Close, "收起提示", false) {
                                self.q.notice.clear()
                            }
                        });
                }
                if self.q.items.is_empty() {
                    self.home(ui)
                } else {
                    self.workspace(ui)
                }
            });
            self.dialogs(ui);
            #[cfg(target_arch = "wasm32")]
            self.q.announce();
        });
        #[cfg(not(target_arch = "wasm32"))]
        if self.q.working() {
            ui.request_repaint_after(Duration::from_millis(26))
        }
    }
}
fn tool(ui: &mut Ui, icon: I, tip: &str, disabled: bool) -> bool {
    ui.button(tip)
        .icon(icon)
        .icon_only()
        .ghost()
        .tooltip(tip)
        .disabled(disabled)
        .clicked()
}
#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), cpui::Error> {
    let mut app = Studio::new();
    app.q
        .add(std::env::args_os().skip(1).map(PathBuf::from).collect());
    let opts = cpui::Options::new("Font Converter 3.0")
        .size(1060, 730)
        .min_size(800, 610)
        .centered()
        .theme(theme(false))
        .icon(app.logo.clone())
        .app_id("io.github.mdfox.fontconverter3");
    cpui::run(opts, app)
}
#[cfg(target_arch = "wasm32")]
fn main() {
    let options = cpui::Options::new("Font Converter 3.0")
        .canvas("cpui")
        .theme(theme(false))
        .font(cpui::FontSpec::Bytes(include_bytes!("../assets/ui.ttf")));
    cpui::run(options, Studio::new()).expect("CPUI Web");
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
