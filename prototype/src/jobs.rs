use crate::art::{self, Sample};
use engine::{Batch, ErrorCode, Event, Existing, Format, Item, Plan, Status};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, TryRecvError},
    },
    thread,
};

pub use crate::format::{display, label, size};
pub fn problem(code: Option<ErrorCode>) -> &'static str {
    match code {
        Some(ErrorCode::OutputConflict) => "目标重名",
        Some(ErrorCode::OutputExists) => "已存在",
        Some(ErrorCode::InputNotFound | ErrorCode::InputUnreadable) => "无法读取",
        Some(ErrorCode::InvalidFont) => "字体无效",
        Some(ErrorCode::UnsupportedFormat) => "格式不支持",
        Some(ErrorCode::InputTooLarge) => "文件过大",
        Some(ErrorCode::OutputUnwritable) => "无法保存",
        _ => "转换失败",
    }
}
fn identity(p: &Path) -> String {
    let s = p.to_string_lossy();
    if cfg!(windows) {
        s.to_lowercase()
    } else {
        s.into_owned()
    }
}
// The original scanner checks all sources. Reconcile removed competitors before displaying the plan.
// Existing files always remain protected by the engine's no-clobber commit.
pub fn reconcile(plan: &mut Plan, excluded: &HashSet<PathBuf>, number: bool) {
    plan.items.retain(|i| !excluded.contains(&i.input));
    let mut counts = HashMap::<String, usize>::new();
    for i in &plan.items {
        *counts.entry(identity(&i.output)).or_default() += 1
    }
    let mut used: HashSet<_> = counts.keys().cloned().collect();
    for (id, i) in plan.items.iter_mut().enumerate() {
        i.id = id;
        let conflict = i.error_code == Some(ErrorCode::OutputConflict);
        if !conflict && i.status != Status::Skipped {
            continue;
        }
        if i.input_bytes > 256 * 1024 * 1024 {
            i.fail(engine::Error::new(
                ErrorCode::InputTooLarge,
                "文件超过 256 MB",
            ));
            continue;
        }
        let multiple = counts[&identity(&i.output)] > 1;
        if number && (multiple || i.output.exists()) {
            let mut stem = i.output.file_stem().unwrap_or_default().to_os_string();
            stem.push(" (");
            for k in 2.. {
                let mut name = stem.clone();
                name.push(format!("{k}).{}", i.output_format.extension()));
                let p = i.output.with_file_name(name);
                if !p.exists() && used.insert(identity(&p)) {
                    i.output = p;
                    break;
                }
            }
        } else if !multiple && excluded.contains(&i.output) && i.output.exists() {
            i.status = Status::Skipped;
            i.error_code = None;
            i.message = Some("输出文件已存在".into());
            continue;
        } else if multiple || i.output.exists() {
            continue;
        }
        i.error_code = None;
        i.message = None;
        i.status = Status::Queued;
    }
}
fn render_item(item: &Item) -> Option<Sample> {
    if item.input_bytes > 64 * 1024 * 1024 {
        return None;
    }
    let data = if item.input_format == Format::Woff2 {
        let tmp = tempfile::tempdir().ok()?;
        let mut i = item.clone();
        i.output = tmp.path().join("preview");
        engine::convert(&i, Existing::Skip).ok()?;
        fs::read(&i.output).ok()?
    } else {
        fs::read(&item.input).ok()?
    };
    art::sample(&data)
}
type Thumb = (usize, Option<Sample>);
#[derive(Default)]
pub struct Queue {
    pub paths: Vec<PathBuf>,
    pub excluded: HashSet<PathBuf>,
    pub options: engine::Options,
    pub number: bool,
    pub items: Vec<Item>,
    pub selected: usize,
    pub notice: String,
    pub done: bool,
    pub previews: HashMap<usize, Option<Sample>>,
    scan: Option<Receiver<Plan>>,
    batch: Option<Batch>,
    preview: Option<Receiver<Thumb>>,
}
impl Queue {
    pub fn busy(&self) -> bool {
        self.scanning() || self.running()
    }
    pub fn running(&self) -> bool {
        self.batch.is_some()
    }
    pub fn scanning(&self) -> bool {
        self.scan.is_some()
    }
    pub fn cancelling(&self) -> bool {
        self.batch
            .as_ref()
            .is_some_and(|b| b.cancel.load(Ordering::Acquire))
    }
    pub fn add(&mut self, paths: Vec<PathBuf>) {
        if self.busy() || paths.is_empty() {
            return;
        }
        let mut seen: HashSet<_> = self.paths.iter().cloned().collect();
        for p in paths {
            if let Ok(path) = fs::canonicalize(&p) {
                self.excluded.retain(|e| !e.starts_with(&path));
            }
            if seen.insert(p.clone()) {
                self.paths.push(p)
            }
        }
        self.rescan()
    }
    pub fn rescan(&mut self) {
        if self.busy() {
            return;
        }
        self.done = false;
        self.notice.clear();
        if self.paths.is_empty() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.scan = Some(rx);
        let (paths, options, excluded, number) = (
            self.paths.clone(),
            self.options.clone(),
            self.excluded.clone(),
            self.number,
        );
        thread::spawn(move || {
            let mut plan = engine::scan(&paths, &options);
            reconcile(&mut plan, &excluded, number);
            let _ = tx.send(plan);
        });
    }
    pub fn remove(&mut self, id: usize) {
        if self.busy() {
            return;
        }
        if let Some(i) = self.items.get(id) {
            self.excluded.insert(i.input.clone());
            if self.items.len() == 1 {
                self.clear()
            } else {
                if id < self.selected {
                    self.selected -= 1
                }
                self.rescan()
            }
        }
    }
    pub fn clear(&mut self) {
        if self.busy() {
            return;
        }
        let jobs = self.options.jobs;
        let number = self.number;
        *self = Self::default();
        self.options.jobs = jobs;
        self.number = number;
    }
    pub fn start(&mut self) {
        if self.busy() || !self.items.iter().any(|i| i.status == Status::Queued) {
            return;
        }
        let plan = Plan {
            items: self.items.clone(),
            warnings: vec![],
        };
        match engine::start(plan, self.options.clone(), Arc::new(AtomicBool::new(false))) {
            Ok(batch) => {
                self.batch = Some(batch);
                self.done = false;
            }
            Err(e) => self.notice = e.message,
        }
    }
    // Preserve planned paths, successful items and numbering on retry.
    pub fn retry(&mut self) {
        if self.busy() {
            return;
        }
        for item in &mut self.items {
            if matches!(item.status, Status::Failed | Status::Cancelled)
                && !matches!(
                    item.error_code,
                    Some(ErrorCode::OutputConflict | ErrorCode::InputTooLarge)
                )
            {
                item.status = Status::Queued;
                item.error_code = None;
                item.message = None;
                self.previews.remove(&item.id);
            }
        }
        self.start();
    }
    pub fn cancel(&self) {
        if let Some(b) = &self.batch {
            b.cancel.store(true, Ordering::Release)
        }
    }
    pub fn preview(&mut self, id: usize) {
        if self.scanning()
            || self.preview.is_some()
            || self.previews.contains_key(&id)
            || id >= self.items.len()
        {
            return;
        }
        if self.previews.len() >= 64 {
            let selected = self.selected;
            if let Some(&old) = self
                .previews
                .keys()
                .filter(|&&k| k != selected)
                .max_by_key(|k| k.abs_diff(id))
            {
                self.previews.remove(&old);
            }
        }
        let (tx, rx) = mpsc::channel();
        self.preview = Some(rx);
        let item = self.items[id].clone();
        thread::spawn(move || {
            let _ = tx.send((id, render_item(&item)));
        });
    }
    pub fn working(&self) -> bool {
        self.busy() || self.preview.is_some()
    }
    pub fn tick(&mut self) {
        if let Some(rx) = &self.scan {
            match rx.try_recv() {
                Ok(plan) => {
                    self.scan = None;
                    self.preview = None;
                    self.previews.clear();
                    self.items = plan.items;
                    self.selected = self.selected.min(self.items.len().saturating_sub(1));
                    if let Some(w) = plan.warnings.first() {
                        self.notice = format!(
                            "{} 项未导入  ·  {}  ·  {}",
                            plan.warnings.len(),
                            label(&w.path),
                            problem(Some(w.error_code))
                        );
                    } else if self.items.is_empty() {
                        self.notice = "没有找到可转换的字体".into();
                    }
                    if self.items.is_empty() {
                        self.paths.clear();
                        self.excluded.clear();
                    }
                }
                Err(TryRecvError::Disconnected) => {
                    self.scan = None;
                    self.notice = "扫描中断，请重新添加".into();
                    self.items.clear();
                    self.paths.clear();
                }
                _ => {}
            }
        }
        if let Some(rx) = &self.preview {
            match rx.try_recv() {
                Ok((id, sample)) => {
                    self.previews.insert(id, sample);
                    self.preview = None
                }
                Err(TryRecvError::Disconnected) => self.preview = None,
                _ => {}
            }
        }
        if let Some(batch) = &self.batch {
            for _ in 0..512 {
                match batch.events.try_recv() {
                    Ok(Event::Item { item, .. }) => {
                        let id = item.id;
                        self.items[id] = item
                    }
                    Ok(Event::Finished { items, .. }) => {
                        // Rescanning a directory must not enqueue files written by this batch.
                        for i in items.iter().filter(|i| i.status == Status::Succeeded) {
                            self.excluded.insert(i.output.clone());
                        }
                        self.items = items;
                        self.done = true;
                        self.batch = None;
                        break;
                    }
                    Err(TryRecvError::Disconnected) => {
                        engine::fail_unfinished_items(&mut self.items);
                        self.batch = None;
                        self.done = true;
                        break;
                    }
                    Err(TryRecvError::Empty) => break,
                }
            }
        }
    }
}
