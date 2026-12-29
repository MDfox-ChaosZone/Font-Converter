//! Browser adapter. Only the browser owns File handles, worker instances and output Blobs.
pub use crate::format::{display, label, size};
use crate::{I, Ui, art};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    path::PathBuf,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = FC)]
    pub fn pick(folder: bool);
    #[wasm_bindgen(js_namespace = FC)]
    fn read(id: u32);
    #[wasm_bindgen(js_namespace = FC)]
    fn release(id: u32);
    #[wasm_bindgen(js_namespace = FC)]
    fn convert(id: u32);
    #[wasm_bindgen(js_namespace = FC)]
    fn abort(id: u32);
    #[wasm_bindgen(js_namespace = FC)]
    fn save(id: u32, name: &str);
    #[wasm_bindgen(js_namespace = FC)]
    fn archive(ids: &[u32], names: &str);
    #[wasm_bindgen(js_namespace = FC)]
    fn availability(enabled: bool);
    #[wasm_bindgen(js_namespace = FC)]
    fn status(message: &str);
}
enum Event {
    Add(Item),
    Imported(String),
    Reading,
    Drag(bool),
    Preview(u32, Vec<u8>),
    Done(u32, u32, String),
    Saved(String),
}
thread_local! {
    static EVENTS:RefCell<Vec<Event>>=const { RefCell::new(Vec::new()) };
    static WAKE:RefCell<Option<cpui::Waker>>=const { RefCell::new(None) };
}
fn send(event: Event) {
    EVENTS.with_borrow_mut(|q| q.push(event));
    WAKE.with_borrow(|w| {
        if let Some(w) = w {
            w.wake()
        }
    });
}
#[wasm_bindgen]
pub fn drag(active: bool) {
    send(Event::Drag(active));
}
#[wasm_bindgen]
pub fn reading() {
    send(Event::Reading);
}
#[wasm_bindgen]
pub fn imported(error: String) {
    send(Event::Imported(error));
}
#[wasm_bindgen]
pub fn previewed(id: u32, bytes: Vec<u8>) {
    send(Event::Preview(id, bytes));
}
#[wasm_bindgen]
pub fn converted(id: u32, len: u32, error: String) {
    send(Event::Done(id, len, error));
}
#[wasm_bindgen]
pub fn archived(error: String) {
    send(Event::Saved(error));
}
#[wasm_bindgen]
pub fn add_file(id: u32, path: String, len: u32, from: String, to: String) {
    let input = PathBuf::from(path);
    let output_format = Format(to.to_ascii_lowercase());
    let output = input.with_extension(output_format.extension());
    send(Event::Add(Item {
        id,
        input,
        output,
        input_format: Format(from.to_ascii_lowercase()),
        output_format,
        input_bytes: len as u64,
        status: Status::Queued,
        error_code: None,
        message: None,
        output_bytes: None,
        saved: false,
    }));
}
pub struct Format(String);
impl Format {
    pub fn extension(&self) -> &str {
        &self.0
    }
}
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum ErrorCode {
    OutputConflict,
    InputTooLarge,
    Invalid,
}
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Status {
    Queued,
    Running,
    Failed,
    Cancelled,
    Succeeded,
}
pub fn problem(code: Option<ErrorCode>) -> &'static str {
    if code == Some(ErrorCode::OutputConflict) {
        "目标重名"
    } else {
        "转换失败"
    }
}
pub struct Item {
    pub id: u32,
    pub input: PathBuf,
    pub output: PathBuf,
    pub input_format: Format,
    pub output_format: Format,
    pub status: Status,
    pub error_code: Option<ErrorCode>,
    pub message: Option<String>,
    pub input_bytes: u64,
    pub output_bytes: Option<u64>,
    saved: bool,
}
#[derive(Default)]
pub struct Summary {
    pub total: usize,
    pub succeeded: usize,
    pub queued: usize,
    pub running: usize,
    pub skipped: usize,
    pub failed: usize,
    pub cancelled: usize,
}
impl Summary {
    pub fn from_items(items: &[Item]) -> Self {
        let mut s = Self {
            total: items.len(),
            ..Self::default()
        };
        for i in items {
            match i.status {
                Status::Queued => s.queued += 1,
                Status::Succeeded => s.succeeded += 1,
                Status::Failed => s.failed += 1,
                Status::Cancelled => s.cancelled += 1,
                Status::Running => s.running += 1,
            }
        }
        s
    }
}
pub struct Options {
    pub jobs: usize,
}
impl Default for Options {
    fn default() -> Self {
        Self { jobs: 2 }
    }
}
#[derive(Default)]
pub struct Queue {
    pub items: Vec<Item>,
    pub selected: usize,
    pub number: bool,
    pub options: Options,
    pub notice: String,
    pub drag: bool,
    pub done: bool,
    pub previews: HashMap<usize, Option<art::Sample>>,
    pending: HashSet<u32>,
    mode: u8,
    packing: bool,
    importing: bool,
    running: bool,
    confirm: Option<Option<usize>>,
    enabled: Option<bool>,
    batch: Vec<Item>,
    editor: Editor,
    announcement: String,
}
impl Queue {
    pub fn tick(&mut self, ui: &mut Ui) {
        WAKE.with_borrow_mut(|w| {
            if w.is_none() {
                *w = Some(ui.waker())
            }
        });
        for e in EVENTS.with_borrow_mut(std::mem::take) {
            match e {
                Event::Drag(on) => self.drag = on,
                Event::Reading => {
                    self.importing = true;
                    self.notice.clear();
                }
                Event::Add(item) => self.batch.push(item),
                Event::Imported(msg) => {
                    self.importing = false;
                    self.items.append(&mut self.batch);
                    self.notice = msg;
                    self.rescan();
                }
                Event::Done(id, len, msg) => {
                    if let Some(i) = self
                        .items
                        .iter_mut()
                        .find(|it| it.id == id && it.status == Status::Running)
                    {
                        if len > 0 {
                            i.status = Status::Succeeded;
                            i.output_bytes = Some(len as u64);
                        } else {
                            i.status = Status::Failed;
                            i.message = Some(msg);
                            i.error_code = Some(ErrorCode::Invalid);
                        }
                    }
                }
                Event::Preview(id, bytes) => {
                    self.pending.remove(&id);
                    if let Some(idx) = self.items.iter().position(|i| i.id == id) {
                        if self.previews.len() >= 48
                            && let Some(k) = self
                                .previews
                                .keys()
                                .max_by_key(|k| k.abs_diff(self.selected))
                                .copied()
                        {
                            self.previews.remove(&k);
                        }
                        self.previews.insert(idx, art::sample(&bytes));
                        if self.editor.id == id {
                            self.editor.load(bytes);
                        }
                    }
                }
                Event::Saved(msg) => {
                    self.packing = false;
                    if msg.is_empty() {
                        for i in &mut self.items {
                            if i.output_bytes.is_some() {
                                i.saved = true;
                            }
                        }
                    }
                    self.notice = msg;
                }
            }
        }
        if self.running {
            self.pump();
        }

        let enabled = !self.busy()
            && self.confirm.is_none()
            && !["settings", "about", "custom"]
                .iter()
                .any(|k| ui.is_dialog_open(*k));
        if self.enabled != Some(enabled) {
            availability(enabled);
            self.enabled = Some(enabled);
        }
    }
    // Canvas has no DOM list for assistive technology. Report meaningful changes only.
    pub fn announce(&mut self) {
        let s = Summary::from_items(&self.items);
        let mut message = if self.importing {
            "正在读取字体".to_owned()
        } else if self.packing {
            "正在打包".to_owned()
        } else if self.items.is_empty() {
            "拖入字体或文件夹".to_owned()
        } else {
            let current = &self.items[self.selected];
            format!(
                "共 {} 项，待转换 {}，转换中 {}，已完成 {}，失败 {}，已取消 {}。已选 {}，输出 {}",
                s.total,
                s.queued,
                s.running,
                s.succeeded,
                s.failed,
                s.cancelled,
                label(&current.input),
                label(&current.output)
            )
        };
        if !self.notice.is_empty() {
            message.push_str(&self.notice);
        }
        if message != self.announcement {
            status(&message);
            self.announcement = message;
        }
    }
    pub fn running(&self) -> bool {
        self.running
    }
    pub fn scanning(&self) -> bool {
        self.importing
    }
    pub fn busy(&self) -> bool {
        self.running || self.importing || self.packing
    }
    pub fn cancelling(&self) -> bool {
        false
    }
    pub fn preview(&mut self, idx: usize) {
        if self.pending.len() >= 2 || self.previews.contains_key(&idx) {
            return;
        }
        if let Some(item) = self.items.get(idx)
            && self.pending.insert(item.id)
        {
            read(item.id);
        }
    }
    pub fn rescan(&mut self) {
        let mut counts = HashMap::new();
        let mut taken = HashSet::new();
        for i in &mut self.items {
            if i.status == Status::Succeeded {
                taken.insert(display(&i.output).to_lowercase());
                continue;
            }
            i.output = i.input.with_extension(i.output_format.extension());
            *counts
                .entry(display(&i.output).to_lowercase())
                .or_insert(0usize) += 1;
            if i.error_code == Some(ErrorCode::OutputConflict) {
                i.error_code = None;
                i.status = Status::Queued;
            }
        }
        for i in &mut self.items {
            if i.status == Status::Succeeded {
                continue;
            }
            let key = display(&i.output).to_lowercase();
            if self.number {
                let stem = i
                    .output
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let mut n = 2;
                while taken.contains(&display(&i.output).to_lowercase()) {
                    i.output
                        .set_file_name(format!("{stem} ({n}).{}", i.output_format.extension()));
                    n += 1;
                    if counts.contains_key(&display(&i.output).to_lowercase()) {
                        taken.insert(display(&i.output).to_lowercase());
                    }
                }
                taken.insert(display(&i.output).to_lowercase());
            } else if counts[&key] > 1 || taken.contains(&key) {
                i.status = Status::Failed;
                i.error_code = Some(ErrorCode::OutputConflict);
            }
        }
        self.done = false;
    }
    fn discard(&mut self, idx: Option<usize>) {
        if let Some(k) = idx {
            release(self.items.remove(k).id);
            if k < self.selected || self.selected >= self.items.len() {
                self.selected = self.selected.saturating_sub(1);
            }
        } else {
            for i in self.items.drain(..) {
                release(i.id);
            }
            self.selected = 0;
        }
        self.previews.clear();
        self.editor = Editor::default();
        self.notice.clear();
        self.rescan();
    }
    pub fn clear(&mut self) {
        if self
            .items
            .iter()
            .any(|i| i.output_bytes.is_some() && !i.saved)
        {
            self.confirm = Some(None);
        } else {
            self.discard(None);
        }
    }
    pub fn remove(&mut self, idx: usize) {
        let i = &self.items[idx];
        if i.output_bytes.is_some() && !i.saved {
            self.confirm = Some(Some(idx));
        } else {
            self.discard(Some(idx));
        }
    }
    pub fn edit(&mut self, ui: &mut Ui) {
        let id = self.items[self.selected].id;
        if self.editor.id != id {
            self.editor = Editor {
                id,
                text: "Aa".into(),
                ..Editor::default()
            };
            if self.pending.insert(id) {
                read(id);
            }
        }
        ui.open_dialog("custom");
    }
    pub fn edited(&self, idx: usize) -> Option<&cpui::Bitmap> {
        if self.items[idx].id == self.editor.id {
            self.editor.image.as_ref()
        } else {
            self.previews.get(&idx)?.as_ref().map(|p| &p.large)
        }
    }
    pub fn dialogs(&mut self, ui: &mut Ui, sample: &mut u8) {
        self.editor.dialog(ui, sample);
        if self.confirm.is_some() && !ui.is_dialog_open("discard") {
            ui.open_dialog("discard");
        }
        let reply = ui
            .alert_dialog("discard", "移出转换结果？")
            .description("尚未下载的结果会丢失，原文件不受影响。")
            .cancel("返回")
            .confirm("确认移出");
        if reply.confirmed() {
            if let Some(idx) = self.confirm.take() {
                self.discard(idx);
            }
        } else if !ui.is_dialog_open("discard") && self.confirm.is_some() {
            self.confirm = None;
        }
    }
    pub fn start(&mut self) {
        if self.busy() {
            return;
        }
        self.running = true;
        self.notice.clear();
        self.pump();
    }
    fn pump(&mut self) {
        let mut active = self
            .items
            .iter()
            .filter(|i| i.status == Status::Running)
            .count();
        for item in &mut self.items {
            if active >= self.options.jobs {
                break;
            }
            if item.status == Status::Queued {
                item.status = Status::Running;
                convert(item.id);
                active += 1;
            }
        }
        if active == 0 {
            self.running = false;
            self.done = true;
        }
    }
    pub fn cancel(&mut self) {
        for i in &mut self.items {
            if i.status == Status::Running {
                abort(i.id);
            }
            if matches!(i.status, Status::Running | Status::Queued) {
                i.status = Status::Cancelled;
            }
        }
        self.running = false;
        self.done = true;
    }
    pub fn retry(&mut self) {
        for i in &mut self.items {
            if matches!(i.status, Status::Failed | Status::Cancelled)
                && i.error_code != Some(ErrorCode::OutputConflict)
            {
                i.status = Status::Queued;
                i.error_code = None;
                i.message = None;
            }
        }
        self.start();
    }
    pub fn download_options(&mut self, ui: &mut Ui) {
        ui.row().w_fill().items_center().children(|ui| {
            ui.text("下载方式").muted().text_size(13);
            ui.spacer();
            let busy = self.busy();
            ui.select(
                &mut self.mode,
                &[(0, "自动打包"), (1, "打包下载 ZIP"), (2, "逐个下载")],
            )
            .w(146)
            .disabled(busy);
        });
    }
    pub fn download_one(&mut self, idx: usize) {
        let i = &mut self.items[idx];
        i.saved = true;
        save(i.id, &label(&i.output));
    }
    pub fn download_button(&mut self, ui: &mut Ui) {
        let count = self
            .items
            .iter()
            .filter(|i| i.output_bytes.is_some())
            .count();
        if count == 0 {
            return;
        }
        let zip = self.mode == 1 || (self.mode == 0 && count > 1);
        let button = if self.packing {
            "正在打包…"
        } else if zip {
            "下载 ZIP"
        } else {
            "下载字体"
        };
        let idx = if self.items[self.selected].output_bytes.is_some() {
            self.selected
        } else {
            self.items
                .iter()
                .position(|i| i.output_bytes.is_some())
                .unwrap()
        };
        if ui
            .button(button)
            .icon(I::Download)
            .large()
            .w_fill()
            .primary()
            .disabled(self.busy())
            .clicked()
        {
            if zip {
                let mut ids = Vec::new();
                let mut names = Vec::new();
                for i in &self.items {
                    if i.output_bytes.is_some() {
                        ids.push(i.id);
                        names.push(display(&i.output));
                    }
                }
                self.packing = true;
                archive(&ids, &names.join("\n"));
            } else {
                self.download_one(idx);
            }
        }
    }
}

#[derive(Default)]
struct Editor {
    id: u32,
    bytes: Vec<u8>,
    text: String,
    axes: Vec<(ttf_parser::VariationAxis, f32)>,
    image: Option<cpui::Bitmap>,
    loaded: bool,
}
impl Editor {
    fn load(&mut self, bytes: Vec<u8>) {
        self.loaded = true;
        if let Ok(face) = ttf_parser::Face::parse(&bytes, 0) {
            self.axes = face
                .variation_axes()
                .into_iter()
                .filter(|a| !a.hidden && a.min_value < a.max_value)
                .map(|a| (a, a.def_value))
                .collect();
        }
        self.bytes = bytes;
        self.render();
    }
    fn render(&mut self) {
        self.image = art::adjusted(&self.bytes, &self.text, &self.axes);
    }
    fn dialog(&mut self, ui: &mut Ui, sample: &mut u8) {
        ui.dialog("custom").title("调整预览").children(|ui| {
            ui.column().w_fill().gap(12).children(|ui| {
                ui.column()
                    .w_fill()
                    .h(126)
                    .bg(crate::c(0xffd6c6))
                    .rounded(10)
                    .center()
                    .children(|ui| {
                        if let Some(bitmap) = &self.image {
                            ui.image(bitmap).size(210, 107);
                        } else {
                            ui.text(if !self.loaded {
                                "正在读取字体…"
                            } else if self.bytes.is_empty() {
                                "暂无轮廓预览"
                            } else {
                                "缺少对应字形"
                            })
                            .text_color(crate::c(0x372928));
                        }
                    });
                let mut change = ui
                    .text_input(&mut self.text)
                    .placeholder("输入预览文字")
                    .w_fill()
                    .max_length(32)
                    .changed();
                if !self.axes.is_empty() {
                    ui.text("可变字体轴 · 仅影响预览").muted().text_size(13);
                    let height = (self.axes.len() * 40).min(160);
                    ui.scroll().w_fill().h(height as f32).children(|ui| {
                        for (axis, value) in &mut self.axes {
                            ui.row()
                                .items_center()
                                .w_fill()
                                .gap(8)
                                .h(40)
                                .children(|ui| {
                                    let label = match &axis.tag.to_bytes() {
                                        b"wght" => "字重".to_string(),
                                        b"wdth" => "字宽".to_string(),
                                        b"opsz" => "光学尺寸".to_string(),
                                        b"slnt" => "倾斜".to_string(),
                                        _ => axis.tag.to_string(),
                                    };
                                    ui.text(label).w(68).text_size(13);
                                    change |=
                                        ui.slider(value, axis.min_value..=axis.max_value).changed();
                                    ui.text(format!("{value:.1}")).w(56).text_size(13);
                                });
                        }
                    });
                }
                if change {
                    self.render();
                    ui.request_repaint();
                }
                ui.row().w_fill().gap(10).children(|ui| {
                    if ui.button("重置").outline().clicked() {
                        self.text = "Aa".into();
                        for (a, v) in &mut self.axes {
                            *v = a.def_value;
                        }
                        self.render();
                        ui.request_repaint();
                    }
                    if ui.button("完成").primary().w_fill().clicked() {
                        if self.image.is_some() {
                            *sample = 3;
                        }
                        ui.close_dialog("custom");
                    }
                });
            });
        });
    }
}
