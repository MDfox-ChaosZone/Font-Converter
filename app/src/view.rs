use super::*;
use cpui::{CursorIcon, Rect, Sizing};
const SWATCH: [u32; 5] = [0xffd6c6, 0xcfcdfb, 0xf9dd8c, 0xbfe5db, 0xc3ddfb];
fn compact_window(w: f32, h: f32) -> bool {
    w <= 960. || h <= 705.
}
fn side_padding(w: f32, h: f32) -> f32 {
    if w < 420. {
        10.
    } else if compact_window(w, h) {
        16.
    } else {
        (w * 0.024).clamp(18., 36.)
    }
}
fn rule(ui: &mut Ui) {
    let t = ui.theme();
    ui.row().w_fill().h(1).bg(t.border);
}
fn small(ui: &mut Ui, s: impl std::fmt::Display) {
    ui.text(s).text_size(13).muted();
}
fn accent(t: Theme) -> Color {
    if t.is_dark() {
        c(0xff8b76)
    } else {
        c(0xd54028)
    }
}
fn pill(ui: &mut Ui, s: &str, bg: Color, fg: Color) {
    ui.row()
        .bg(bg)
        .rounded(6)
        .px(7)
        .h(22)
        .center()
        .children(|ui| {
            ui.text(s).text_size(12).font_semibold().text_color(fg);
        });
}
impl Studio {
    fn dragging(&self, ui: &Ui) -> bool {
        #[cfg(target_arch = "wasm32")]
        if self.q.drag {
            return true;
        }
        ui.files_hovering()
    }
    pub(super) fn header(&mut self, ui: &mut Ui) {
        let t = ui.theme();
        let (w, h) = ui.window_size();
        ui.row()
            .w_fill()
            .h(if compact_window(w, h) { 58 } else { 68 })
            .px(side_padding(w, h))
            .gap(if w < 420. { 4 } else { 10 })
            .bg(t.surface)
            .items_center()
            .children(|ui| {
                ui.image(&self.logo).size(34, 34);
                ui.text("Font Converter")
                    .font_bold()
                    .letter_spacing(-0.5)
                    .text_size(if w < 420. { 16 } else { 21 });
                if w >= 380. {
                    pill(ui, "3.0", t.muted, t.muted_foreground);
                }
                ui.spacer();
                if tool(
                    ui,
                    if self.dark { I::Sun } else { I::Moon },
                    "切换明暗主题",
                    false,
                ) {
                    self.dark = !self.dark;
                    ui.request_repaint()
                }
                if tool(ui, I::Settings, "转换设置", false) {
                    ui.open_dialog("settings")
                }
                // Fit the text inside the same square target as the two icons.
                let mut toolbar = t;
                toolbar.spacing = 2.;
                ui.with_theme(toolbar, |ui| {
                    if ui.button("关于").w(36).ghost().clicked() {
                        ui.open_dialog("about")
                    }
                });
            });
        rule(ui)
    }
    pub(super) fn home(&mut self, ui: &mut Ui) {
        let t = ui.theme();
        let drag = self.dragging(ui);
        let (w, h) = ui.window_size();
        let vertical = if compact_window(w, h) {
            16.
        } else {
            (h * 0.033).clamp(16., 34.)
        };
        let hero_width = (if w < 760. {
            (w * 0.82).min(370.)
        } else {
            w * 0.43
        })
        .min(h * 0.53)
        .min(470.);
        ui.column()
            .fill()
            .px(side_padding(w, h))
            .py(vertical)
            .children(|ui| {
                ui.stack()
                    .fill()
                    .bg(if drag {
                        t.surface.mix(t.accent, 0.06)
                    } else {
                        t.surface
                    })
                    .border(1.5, if drag { t.accent } else { t.border_strong })
                    .border_dashed()
                    .rounded(20)
                    .overflow_hidden()
                    .children(|ui| {
                        ui.canvas(Sizing::FILL, Sizing::FILL).paint(|p| {
                            let (w, h) = p.size();
                            for x in (21..w as usize).step_by(22) {
                                for y in (21..h as usize).step_by(22) {
                                    let dx = (x as f32 - w / 2.) / w;
                                    let dy = (y as f32 - h / 2.) / h;
                                    let opacity = ((dx * dx + dy * dy) * 3. - 0.13).clamp(0., 0.48);
                                    p.rect(
                                        Rect::new(x as f32, y as f32, 1.5, 1.5),
                                        t.muted_foreground.alpha(opacity * 0.48),
                                    )
                                }
                            }
                        });
                        ui.column()
                            .fill()
                            .center()
                            .gap((h * 0.02).clamp(10., 19.))
                            .children(|ui| {
                                ui.image(&self.hero)
                                    .size(hero_width, hero_width * 224. / 420.)
                                    .alt("OTF、WOFF2 与 TTF 字卡");
                                ui.text(if self.q.scanning() {
                                    "正在读取字体…"
                                } else if drag {
                                    "松开鼠标，加入队列"
                                } else {
                                    "拖入字体或文件夹"
                                })
                                .font_bold()
                                .text_size(if w < 760. {
                                    (w * 0.0645).clamp(21., 26.)
                                } else {
                                    (h * 0.041).clamp(26., 34.)
                                });
                                ui.row().gap(10).items_center().children(|ui| {
                                    ui.text("TTF  /  OTF").font_medium().muted().text_size(15);
                                    ui.icon(I::ArrowLeftRight).size(18).text_color(accent(t));
                                    ui.text("WOFF2").font_medium().muted().text_size(15);
                                });
                                ui.row().mt(9).gap(12).children(|ui| {
                                    if ui
                                        .button("选择字体")
                                        .icon(I::Plus)
                                        .primary()
                                        .large()
                                        .w(((w - 42.) / 2.).min(148.))
                                        .disabled(self.q.busy())
                                        .clicked()
                                    {
                                        Self::pick(ui, false)
                                    }
                                    if ui
                                        .button("选择文件夹")
                                        .icon(I::Folder)
                                        .outline()
                                        .large()
                                        .w(((w - 42.) / 2.).min(148.))
                                        .disabled(self.q.busy())
                                        .clicked()
                                    {
                                        Self::pick(ui, true)
                                    }
                                });
                            });
                    });
            });
    }
    pub(super) fn dialogs(&mut self, ui: &mut Ui) {
        ui.dialog("settings").title("转换设置").children(|ui| {
            ui.column().w_fill().gap(16).pt(10).children(|ui| {
                ui.row().w_fill().items_center().children(|ui| {
                    ui.text("并行任务");
                    ui.spacer();
                    let n = self.q.options.jobs;
                    if tool(ui, I::Minus, "减少", n <= 1 || self.q.busy()) {
                        self.q.options.jobs -= 1
                    }
                    ui.text(n)
                        .font_semibold()
                        .w(28)
                        .text_align(cpui::Align::Center);
                    if tool(
                        ui,
                        I::Plus,
                        "增加",
                        n >= if cfg!(target_arch = "wasm32") { 4 } else { 32 } || self.q.busy(),
                    ) {
                        self.q.options.jobs += 1
                    }
                });
                rule(ui);
                ui.row().w_fill().items_center().children(|ui| {
                    ui.text("重名时自动编号");
                    ui.spacer();
                    let busy = self.q.busy();
                    if ui.switch(&mut self.q.number, "").disabled(busy).changed() {
                        self.q.rescan()
                    }
                });
                small(
                    ui,
                    if cfg!(target_arch = "wasm32") {
                        "仅检查本批次的输出名称，下载目录中的重名文件由浏览器处理。"
                    } else {
                        "关闭时跳过已有文件，标记同名冲突。始终保留原文件。"
                    },
                );
                small(ui, "本次设置仅在当前窗口生效。");
                if ui.button("完成").w_fill().primary().clicked() {
                    ui.close_dialog("settings")
                }
            });
        });
        ui.dialog("about").title("Font Converter 3.0").children(|ui| {
            let platform = if cfg!(target_arch = "wasm32") { "CPUI Web" } else { "CPUI" };
            ui.text(format!("{platform}  ·  {}", env!("CARGO_PKG_VERSION"))).muted();
            ui.text("将 TTF / OTF 压缩为 WOFF2，或根据 WOFF2 的字体类型还原为 TTF / OTF。暂不支持字体集合和 WOFF1。");
            #[cfg(target_arch="wasm32")]
            ui.text("下载前请保持页面打开。单个输入上限 256 MiB，WOFF2 解压上限 128 MiB，预览上限 64 MiB。");
            if ui.button("关闭").w_fill().clicked() {
                ui.close_dialog("about")
            }
        });
        #[cfg(target_arch = "wasm32")]
        self.q.dialogs(ui, &mut self.sample);
        #[cfg(not(target_arch = "wasm32"))]
        if ui
            .alert_dialog("quit", "取消转换并退出？")
            .description("正在处理的字体会在完成后保存，尚未开始的任务将取消。")
            .cancel("继续转换")
            .confirm("取消并退出")
            .confirmed()
        {
            self.q.cancel();
            self.leaving = true;
            ui.request_repaint()
        }
    }
}

impl Studio {
    pub(super) fn workspace(&mut self, ui: &mut Ui) {
        let t = ui.theme();
        let (w, h) = ui.window_size();
        let mobile = w < 760.;
        let compact = mobile
            || h < 700.
            || !self.q.notice.is_empty()
            || self.q.items.iter().any(|it| match it.status {
                Status::Failed | Status::Cancelled => true,
                #[cfg(not(target_arch = "wasm32"))]
                Status::Skipped => true,
                _ => false,
            });
        let slim = w < 965.;
        let s = Summary::from_items(&self.q.items);
        let busy = self.q.busy();
        self.q.preview(self.q.selected);
        let layout = if mobile { ui.column() } else { ui.row() };
        layout
            .fill()
            .p(if mobile {
                10
            } else if compact || slim {
                16
            } else {
                24
            })
            .gap(if mobile {
                10
            } else if slim {
                14
            } else {
                20
            })
            .children(|ui| {
                let drag = self.dragging(ui);
                ui.column()
                    .fill()
                    .bg(t.surface)
                    .border(1, if drag { t.accent } else { t.border })
                    .rounded(16)
                    .overflow_hidden()
                    .children(|ui| {
                        ui.row()
                            .w_fill()
                            .h(if compact { 56 } else { 70 })
                            .px(if mobile {
                                8
                            } else if slim {
                                12
                            } else {
                                20
                            })
                            .gap(if mobile { 3 } else { 9 })
                            .items_center()
                            .children(|ui| {
                                ui.text("字体队列")
                                    .text_size(if mobile { 16 } else { 19 })
                                    .font_bold();
                                pill(ui, &s.total.to_string(), t.muted, t.muted_foreground);
                                ui.spacer();
                                if w < 375. {
                                    if tool(ui, I::Plus, "添加字体", busy) {
                                        Self::pick(ui, false)
                                    }
                                } else if ui
                                    .button("添加字体")
                                    .icon(I::Plus)
                                    .outline()
                                    .disabled(busy)
                                    .clicked()
                                {
                                    Self::pick(ui, false)
                                }
                                if tool(ui, I::FolderPlus, "添加文件夹", busy) {
                                    Self::pick(ui, true)
                                }
                                ui.column().h(18).w(1).bg(t.border);
                                if tool(ui, I::Trash, "清空队列", busy) {
                                    self.q.clear();
                                }
                            });
                        rule(ui);
                        if self.q.items.is_empty() {
                            ui.spacer();
                            return;
                        }
                        let mut remove = None;
                        #[cfg(target_arch = "wasm32")]
                        let mut save = None;
                        ui.list(self.q.items.len())
                            .fill()
                            .row_height(if compact { 74 } else { 88 })
                            .show(|ui, i| {
                                self.q.preview(i);
                                let item = &self.q.items[i];
                                let selected = i == self.q.selected;
                                let preview = self.q.previews.get(&i).and_then(Option::as_ref);
                                let path = display(&item.input);
                                let tint = if selected {
                                    t.surface
                                        .mix(t.accent, if self.dark { 0.13 } else { 0.065 })
                                } else {
                                    t.surface
                                };
                                let (_, r) = ui
                                    .row()
                                    .fill()
                                    .items_center()
                                    .bg(tint)
                                    .gap(if slim { 9 } else { 14 })
                                    .pr(if slim { 7 } else { 14 })
                                    .hover(|st| st.bg(if selected { tint } else { t.muted }))
                                    .children_with_response(|ui| {
                                        ui.column().w(3).h_fill().bg(if selected {
                                            t.accent
                                        } else {
                                            tint
                                        });
                                        let n = if compact || slim { 46 } else { 56 };
                                        ui.column()
                                            .size(n, n)
                                            .rounded(11)
                                            .bg(c(SWATCH[i % 5]))
                                            .center()
                                            .children(|ui| {
                                                if let Some(th) = preview {
                                                    ui.image(&th.small)
                                                        .size(n - 12, (n - 12) as f32 * 74. / 104.);
                                                } else {
                                                    ui.icon(I::Type)
                                                        .size(20)
                                                        .text_color(c(0x383639));
                                                }
                                            });
                                        ui.column().w_fill().gap(6).children(|ui| {
                                            ui.text(label(&item.input))
                                                .text_size(if slim { 14 } else { 16 })
                                                .font_semibold()
                                                .truncate()
                                                .w_fill()
                                                .tooltip(&path);
                                            ui.row().w_fill().gap(7).items_center().children(
                                                |ui| {
                                                    let from = item
                                                        .input_format
                                                        .extension()
                                                        .to_ascii_uppercase();
                                                    let to = item
                                                        .output_format
                                                        .extension()
                                                        .to_ascii_uppercase();
                                                    ui.text(from)
                                                        .text_size(12)
                                                        .font_medium()
                                                        .muted();
                                                    ui.icon(I::ArrowRight)
                                                        .size(13)
                                                        .text_color(t.muted_foreground);
                                                    ui.text(to).text_size(12).font_medium().muted();
                                                    if !slim
                                                        || (item.output_bytes.is_none()
                                                            && w >= 365.)
                                                    {
                                                        ui.text("·").muted();
                                                        small(ui, size(item.input_bytes));
                                                        if let Some(n) = item.output_bytes {
                                                            ui.icon(I::ArrowRight)
                                                                .size(13)
                                                                .text_color(t.muted_foreground);
                                                            small(ui, size(n));
                                                        }
                                                    }
                                                },
                                            );
                                        });
                                        let (txt, color, icon) = match item.status {
                                            Status::Queued => {
                                                ("待转换", t.muted_foreground, I::Clock)
                                            }
                                            #[cfg(not(target_arch = "wasm32"))]
                                            Status::Skipped => {
                                                ("已跳过", t.muted_foreground, I::ArrowRight)
                                            }
                                            Status::Running => ("转换中", accent(t), I::Refresh),
                                            Status::Failed => {
                                                (problem(item.error_code), accent(t), I::Warning)
                                            }
                                            Status::Cancelled => {
                                                ("已取消", t.muted_foreground, I::Stop)
                                            }
                                            Status::Succeeded => ("已完成", t.success, I::Check),
                                        };
                                        ui.row().items_center().gap(5).children(|ui| {
                                            ui.icon(icon).size(15).text_color(color);
                                            if !mobile
                                                || (item.status == Status::Failed && w >= 360.)
                                            {
                                                ui.text(txt)
                                                    .text_size(13)
                                                    .text_color(color)
                                                    .tooltip(
                                                        item.message.as_deref().unwrap_or(txt),
                                                    );
                                            }
                                        });
                                        #[cfg(target_arch = "wasm32")]
                                        if item.status == Status::Succeeded
                                            && tool(ui, I::Download, "下载字体", busy)
                                        {
                                            save = Some(i);
                                        }
                                        if tool(ui, I::Close, "移出队列", busy) {
                                            remove = Some(i)
                                        }
                                    });
                                if r.hovered() {
                                    ui.set_cursor(CursorIcon::Pointer)
                                }
                                if r.clicked() {
                                    self.q.selected = i;
                                    ui.request_repaint()
                                }
                            });
                        #[cfg(target_arch = "wasm32")]
                        if let Some(i) = save {
                            self.q.download_one(i);
                        }
                        if let Some(i) = remove {
                            self.q.remove(i)
                        }
                        rule(ui);
                        ui.row()
                            .h(if compact { 42 } else { 52 })
                            .w_fill()
                            .px(18)
                            .items_center()
                            .gap(8)
                            .children(|ui| {
                                let total = self.q.items.iter().map(|i| i.input_bytes).sum::<u64>();
                                if self.q.scanning() {
                                    small(ui, "正在更新队列…")
                                } else if self.q.running() {
                                    let done = s.total - s.queued - s.running;
                                    small(ui, format!("已处理 {done} / {}", s.total));
                                    ui.progress(done as f64 / s.total as f64).w_fill();
                                } else if self.q.done || s.queued == 0 {
                                    ui.icon(if s.failed > 0 { I::Warning } else { I::Check })
                                        .text_color(if s.failed > 0 {
                                            accent(t)
                                        } else {
                                            t.success
                                        });
                                    let mut a = vec![];
                                    for (n, word) in [
                                        (s.succeeded, "成功"),
                                        (s.failed, "失败"),
                                        (s.skipped, "跳过"),
                                        (s.cancelled, "取消"),
                                    ] {
                                        if n > 0 {
                                            a.push(format!("{word} {n}"))
                                        }
                                    }
                                    small(ui, a.join("   ·   "));
                                    if s.succeeded == s.total {
                                        let bytes = self
                                            .q
                                            .items
                                            .iter()
                                            .filter_map(|i| i.output_bytes)
                                            .sum::<u64>();
                                        if bytes < total && w >= 390. {
                                            ui.spacer();
                                            ui.text(format!(
                                                "节省 {}  ({:.0}%)",
                                                size(total - bytes),
                                                100. * (total - bytes) as f64 / total as f64
                                            ))
                                            .text_color(t.success)
                                            .font_medium()
                                            .text_size(13);
                                        }
                                    }
                                } else {
                                    ui.icon(I::Layers).size(16).text_color(t.muted_foreground);
                                    small(ui, format!("{} 个文件   ·   {}", s.total, size(total)));
                                    ui.spacer();
                                    if s.failed + s.skipped > 0 {
                                        ui.text(format!("{} 项不会转换", s.failed + s.skipped))
                                            .text_size(13)
                                            .text_color(accent(t));
                                    } else if !mobile {
                                        small(ui, "可继续拖入字体")
                                    }
                                }
                            });
                    });
                if !self.q.items.is_empty() {
                    self.inspector(ui, &s, if slim { 290 } else { 336 }, compact)
                }
            });
    }
    fn inspector(&mut self, ui: &mut Ui, s: &Summary, width: i32, compact: bool) {
        let t = ui.theme();
        let busy = self.q.busy();
        let idx = self.q.selected;
        let output = &self.q.items[idx].output;
        let dst = display(output);
        let name = label(output);
        let selection = self.q.items[idx].status;

        let (w, h) = ui.window_size();
        let mobile = w < 760.;
        let tight = compact && h < 650.;
        let ph = if mobile {
            if h < 655. {
                62
            } else if h < 730. {
                78
            } else {
                108
            }
        } else if tight && (!self.q.notice.is_empty() || s.failed + s.cancelled > 0) {
            66
        } else if tight {
            100
        } else if compact {
            128
        } else {
            170
        };
        let panel = if mobile {
            let extra = if s.failed + s.cancelled > 0 { 48 } else { 0 };
            ui.column().w_fill().h(ph + 290 + extra)
        } else {
            ui.column().w(width).h_fill()
        };
        panel
            .bg(t.surface)
            .border(1, t.border)
            .rounded(16)
            .p(if mobile {
                10
            } else if compact {
                16
            } else {
                20
            })
            .gap(if mobile {
                6
            } else if compact {
                10
            } else {
                15
            })
            .children(|ui| {
                ui.row().w_fill().h(30).items_center().children(|ui| {
                    ui.text("字体预览").text_size(16).font_semibold();
                    ui.spacer();
                    ui.segmented(&mut self.sample)
                        .small()
                        .aria_label("预览内容")
                        .children(|g| {
                            g.item(0, "Aa");
                            g.item(1, "字形");
                            g.item(2, "123");
                        });
                    #[cfg(target_arch = "wasm32")]
                    if tool(ui, I::Settings, "自定义预览文字与可变字体轴", false) {
                        self.q.edit(ui);
                    }
                });
                let preview = self.q.previews.get(&idx).and_then(Option::as_ref);
                let tone = c(SWATCH[idx % 5]);
                ui.stack()
                    .w_fill()
                    .h(ph)
                    .rounded(12)
                    .bg(tone)
                    .overflow_hidden()
                    .children(|ui| {
                        ui.canvas(Sizing::FILL, Sizing::FILL).paint(|p| {
                            let (w, h) = p.size();
                            let line = c(0x252227).alpha(0.16);
                            for y in [0.22, 0.5, 0.78] {
                                p.line((0., h * y), (w, h * y), 1., line)
                            }
                            for x in [18., w - 18.] {
                                p.line((x, 0.), (x, h), 1., line);
                                for y in [h * 0.22, h * 0.78] {
                                    p.line((x - 4., y), (x + 4., y), 1., line);
                                    p.line((x, y - 4.), (x, y + 4.), 1., line);
                                }
                            }
                        });
                        let img = preview.and_then(|p| match self.sample {
                            1 => p.alt.as_ref(),
                            2 => p.digits.as_ref(),
                            _ => Some(&p.large),
                        });
                        #[cfg(target_arch = "wasm32")]
                        let img = if self.sample == 3 {
                            self.q.edited(idx)
                        } else {
                            img
                        };
                        ui.column().fill().center().children(|ui| {
                            if let Some(img) = img {
                                let h = (ph as f32 * 0.57).min(106.);
                                ui.image(img)
                                    .size(h * 510. / 260., h)
                                    .alt("所选字体的轮廓样张");
                            } else {
                                ui.text(if !self.q.previews.contains_key(&idx) {
                                    "正在生成预览…"
                                } else if preview.is_none() {
                                    "暂无轮廓预览"
                                } else {
                                    "缺少对应字形"
                                })
                                .text_color(c(0x373333));
                            }
                        });
                    });
                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    let family = preview
                        .map(|p| p.name.as_str())
                        .filter(|s| !s.is_empty())
                        .unwrap_or("—");
                    ui.text(family)
                        .font_semibold()
                        .w_fill()
                        .truncate()
                        .tooltip(family);
                    let ext = self.q.items[idx]
                        .input_format
                        .extension()
                        .to_ascii_uppercase();
                    pill(ui, &ext, t.muted, t.muted_foreground)
                });
                rule(ui);
                ui.column().w_fill().gap(6).children(|ui| {
                    small(ui, "输出文件");
                    ui.row().w_fill().gap(7).items_center().children(|ui| {
                        ui.icon(I::File).size(16).text_color(t.muted_foreground);
                        ui.text(&name)
                            .w_fill()
                            .font_medium()
                            .truncate()
                            .tooltip(&dst);
                    });
                });
                #[cfg(target_arch = "wasm32")]
                self.q.download_options(ui);
                #[cfg(not(target_arch = "wasm32"))]
                ui.column().w_fill().gap(7).children(|ui| {
                    small(ui, "保存位置");
                    ui.row().w_fill().items_center().gap(4).children(|ui| {
                        let dest = self
                            .q
                            .options
                            .output_dir
                            .as_deref()
                            .map(label)
                            .filter(|v| !v.is_empty())
                            .unwrap_or_else(|| {
                                if self.q.options.output_dir.is_some() {
                                    "已选目录"
                                } else {
                                    "源文件所在目录"
                                }
                                .to_owned()
                            });
                        let dir = self
                            .q
                            .options
                            .output_dir
                            .as_deref()
                            .map(display)
                            .unwrap_or_else(|| dst.clone());
                        if ui
                            .button(if dest.chars().count() > 13 {
                                format!("{}…", dest.chars().take(12).collect::<String>())
                            } else {
                                dest
                            })
                            .w_fill()
                            .outline()
                            .icon(I::Folder)
                            .icon_end(I::ChevronDown)
                            .disabled(busy)
                            .tooltip(dir)
                            .clicked()
                        {
                            ui.show_file_dialog("output", FileDialog::open_folder())
                        }
                        if self.q.options.output_dir.is_some()
                            && tool(ui, I::RotateCcw, "恢复到源文件所在目录", busy)
                        {
                            self.q.options.output_dir = None;
                            self.q.rescan()
                        }
                    });
                });
                ui.row().w_fill().items_center().children(|ui| {
                    small(ui, "文件重名时");
                    ui.spacer();
                    if ui
                        .select(
                            &mut self.q.number,
                            &[
                                (
                                    false,
                                    if cfg!(target_arch = "wasm32") {
                                        "标记冲突"
                                    } else {
                                        "跳过已有文件"
                                    },
                                ),
                                (true, "自动编号"),
                            ],
                        )
                        .w(146)
                        .disabled(busy)
                        .changed()
                    {
                        self.q.rescan()
                    }
                });
                ui.spacer();
                let conflicts = self
                    .q
                    .items
                    .iter()
                    .any(|i| i.error_code == Some(engine::ErrorCode::OutputConflict));
                if !busy && conflicts {
                    if ui
                        .button("重名冲突，点击自动编号")
                        .icon(I::Warning)
                        .ghost()
                        .w_fill()
                        .clicked()
                    {
                        self.q.number = true;
                        self.q.rescan()
                    }
                } else if !busy && selection == Status::Failed {
                    ui.text(if cfg!(target_arch = "wasm32") {
                        "检查字体文件后重试"
                    } else {
                        "检查源文件或更改保存位置后重试"
                    })
                    .text_size(12)
                    .text_color(accent(t));
                } else if !busy && s.skipped > 0 && !tight {
                    small(ui, "已跳过现有文件，可选择自动编号。")
                }
                if self.q.running() {
                    if ui
                        .button(if self.q.cancelling() {
                            "正在取消…"
                        } else {
                            "取消转换"
                        })
                        .icon(I::Stop)
                        .w_fill()
                        .large()
                        .disabled(self.q.cancelling())
                        .clicked()
                    {
                        self.q.cancel()
                    }
                } else if s.queued > 0 || self.q.scanning() {
                    let title = if busy {
                        "正在更新…".into()
                    } else {
                        format!("开始转换  ·  {}", s.queued)
                    };
                    if ui
                        .button(title)
                        .primary()
                        .large()
                        .icon_end(I::ArrowRight)
                        .disabled(busy)
                        .w_fill()
                        .clicked()
                    {
                        self.q.start()
                    }
                } else {
                    #[cfg(target_arch = "wasm32")]
                    self.q.download_button(ui);
                    #[cfg(not(target_arch = "wasm32"))]
                    if s.succeeded > 0 || s.skipped > 0 {
                        let folder = self.q.options.output_dir.clone().or_else(|| {
                            self.q
                                .items
                                .iter()
                                .find(|it| it.id == idx && it.output.is_file())
                                .or_else(|| self.q.items.iter().find(|it| it.output.is_file()))
                                .and_then(|i| i.output.parent().map(Path::to_owned))
                        });
                        if let Some(dir) = folder
                            && ui
                                .button("打开输出目录")
                                .icon(I::FolderOpen)
                                .primary()
                                .large()
                                .w_fill()
                                .tooltip(display(&dir))
                                .clicked()
                            && let Err(e) = Self::open(&dir)
                        {
                            self.q.notice = e.to_string()
                        }
                    }
                    if self.q.items.iter().any(|it| {
                        matches!(it.status, Status::Failed | Status::Cancelled)
                            && it.error_code != Some(engine::ErrorCode::InputTooLarge)
                    }) && !conflicts
                        && ui
                            .button("重试未完成项")
                            .icon(I::Refresh)
                            .w_fill()
                            .clicked()
                    {
                        self.q.retry()
                    }
                }
            });
    }
}
