use crate::{
    icons::Icon,
    queue,
    theme::{ActivePalette, Palette},
    ui::{self, Button},
    *,
};
use font_converter_engine::Summary;

/// Scrollbar thumb placement for the queue list, from its last layout.
struct ScrollGeometry {
    handle: ScrollHandle,
    max: Pixels,
    thumb: Pixels,
    track: Pixels,
    scrolled: Pixels,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Setting {
    Mode,
    Existing,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ToolbarMenu {
    Add,
    More,
}

fn field(label: &'static str, control: impl IntoElement) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(label),
        )
        .child(control)
}

impl Workbench {
    fn toolbar(
        &self,
        total: usize,
        common: Option<font_converter_engine::Format>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let zh = self.zh();
        let p = cx.palette();
        let locked = self.batch.is_some();
        let menu = self.toolbar_menu;
        let count = if let Some(rows) = &self.failed_rows {
            format!("{} {} / {total}", rows.len(), tr(zh, "failed", "项失败"))
        } else {
            let count = format!(
                "{total} {}",
                tr(zh, if total == 1 { "file" } else { "files" }, "个文件")
            );
            match common {
                Some(format) => format!(
                    "{count} · {} {}",
                    tr(zh, "to", "转为"),
                    format.extension().to_uppercase()
                ),
                None => count,
            }
        };
        div()
            .relative()
            .h(px(62.))
            .px_4()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .border_b_1()
            .border_color(p.border)
            .child(
                div()
                    .text_size(px(22.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(tr(zh, "Font queue", "字体队列")),
            )
            .when(total > 0, |el| {
                el.child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_size(px(13.))
                        .text_color(p.muted)
                        .child(count),
                )
            })
            .child(div().flex_1())
            .when(total > 0 || !self.paths.is_empty(), |el| {
                el.child(
                    div()
                        .flex()
                        .items_center()
                        .rounded(px(7.))
                        .border_1()
                        .border_color(p.border)
                        .child(
                            Button::new("add-files")
                                .ghost()
                                .icon(Icon::Plus)
                                .label(tr(zh, "Add", "添加"))
                                .tooltip(tr(zh, "Add fonts · Ctrl+O", "添加字体 · Ctrl+O"))
                                .disabled(locked)
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.choose(true, false, cx)),
                                ),
                        )
                        .child(
                            div().border_l_1().border_color(p.border).child(
                                Button::new("add-menu")
                                    .ghost()
                                    .icon(Icon::Chevron)
                                    .aria(tr(zh, "Folder options", "添加文件夹"))
                                    .tooltip(tr(zh, "Add folder", "添加文件夹"))
                                    .disabled(locked)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.toolbar_menu = (menu != Some(ToolbarMenu::Add))
                                            .then_some(ToolbarMenu::Add);
                                        cx.notify();
                                    })),
                            ),
                        ),
                )
                .child(
                    Button::new("more-menu")
                        .small()
                        .ghost()
                        .label("⋯")
                        .aria(tr(zh, "Queue actions", "队列操作"))
                        .tooltip(tr(zh, "Queue actions", "队列操作"))
                        .disabled(locked)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toolbar_menu =
                                (menu != Some(ToolbarMenu::More)).then_some(ToolbarMenu::More);
                            cx.notify();
                        })),
                )
            })
            .when_some(menu, |el, menu| {
                let action = match menu {
                    ToolbarMenu::Add => Button::new("add-folder")
                        .ghost()
                        .icon(Icon::Folder)
                        .label(tr(zh, "Add folder…", "添加文件夹…"))
                        .on_click(cx.listener(|this, _, _, cx| this.choose(false, false, cx))),
                    ToolbarMenu::More => Button::new("clear")
                        .ghost()
                        .icon(Icon::Trash)
                        .label(tr(zh, "Clear queue", "清空队列"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toolbar_menu = None;
                            this.clear(cx);
                        })),
                };
                el.child(deferred(
                    div()
                        .absolute()
                        .top(px(49.))
                        .right(px(if menu == ToolbarMenu::Add { 56. } else { 16. }))
                        .id("queue-menu")
                        .occlude()
                        .rounded(px(8.))
                        .border_1()
                        .border_color(p.border)
                        .bg(p.surface)
                        .shadow_sm()
                        .p_1()
                        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                            this.toolbar_menu = None;
                            cx.notify();
                        }))
                        .child(action)
                        .when(menu == ToolbarMenu::More, |el| {
                            el.child(div().w(px(190.)).px_2().pb_2().pt_1().child(self.picker(
                                Setting::Existing,
                                [
                                    (Existing::Skip, tr(zh, "Skip", "跳过")),
                                    (Existing::Error, tr(zh, "Report error", "报错")),
                                    (Existing::Overwrite, tr(zh, "Overwrite", "覆盖")),
                                ],
                                self.settings.existing,
                                Self::set_existing,
                                cx,
                            )))
                        }),
                ))
            })
    }

    fn picker<T: Copy + PartialEq + 'static>(
        &self,
        setting: Setting,
        options: [(T, &'static str); 3],
        current: T,
        apply: fn(&mut Self, T, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) -> Div {
        let (id, title) = match setting {
            Setting::Mode => ("mode", tr(self.zh(), "Conversion mode", "转换方向")),
            Setting::Existing => (
                "existing",
                tr(self.zh(), "If output exists", "已有输出文件时"),
            ),
        };
        let p = cx.palette();
        let expanded = self.expanded_setting == Some(setting);
        let locked = self.batch.is_some();
        let selected = options.iter().find(|(v, _)| *v == current).unwrap().1;
        let control = div()
            .flex()
            .flex_col()
            .rounded(px(6.))
            .border_1()
            .border_color(p.border)
            .bg(p.surface)
            .child(
                div()
                    .id(id)
                    .role(Role::Button)
                    .aria_label(SharedString::from(format!("{title}: {selected}")))
                    .aria_expanded(expanded)
                    .h(px(36.))
                    .px_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().child(selected))
                    .child(Icon::Chevron.svg().size(px(14.)).text_color(p.muted))
                    .when_else(
                        locked,
                        |el| el.text_color(p.muted),
                        |el| {
                            el.focusable()
                                .tab_stop(true)
                                .focus_visible(move |s| s.bg(p.selected))
                                .cursor_pointer()
                                .hover(move |s| s.bg(p.hover))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.expanded_setting =
                                        if expanded { None } else { Some(setting) };
                                    cx.notify();
                                }))
                        },
                    ),
            )
            .when(expanded && !locked, |el| {
                el.children(options.into_iter().enumerate().map(|(ix, (value, label))| {
                    div()
                        .id((id, ix))
                        .role(Role::RadioButton)
                        .aria_label(label)
                        .aria_toggled(if current == value {
                            Toggled::True
                        } else {
                            Toggled::False
                        })
                        .focusable()
                        .tab_stop(true)
                        .h(px(30.))
                        .px_3()
                        .flex()
                        .items_center()
                        .gap_2()
                        .cursor_pointer()
                        .focus_visible(move |s| s.bg(p.selected))
                        .hover(move |s| s.bg(p.hover))
                        .child(div().flex_1().child(label))
                        .when(current == value, |el| {
                            el.child(Icon::Check.svg().size(px(14.)).text_color(p.accent))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.expanded_setting = None;
                            if setting == Setting::Existing {
                                this.toolbar_menu = None;
                            }
                            apply(this, value, cx);
                            cx.notify();
                        }))
                }))
            });
        field(title, control)
    }

    fn inspector(&self, width: Pixels, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let zh = self.zh();
        let locked = self.batch.is_some();
        let jobs = self.settings.jobs;
        div()
            .id("inspector")
            .w(width)
            .h_full()
            .flex_none()
            .overflow_y_scroll()
            .px_4()
            .pt_5()
            .pb_4()
            .border_l_1()
            .border_color(p.border)
            .bg(p.background)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .child(
                        div()
                            .text_size(px(23.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(tr(zh, "Conversion settings", "转换设置")),
                    )
                    .child(self.picker(
                        Setting::Mode,
                        [
                            (Mode::Auto, tr(zh, "Auto detect", "自动识别")),
                            (Mode::Encode, tr(zh, "Convert to WOFF2", "转为 WOFF2")),
                            (
                                Mode::Decode,
                                tr(zh, "Restore TTF / OTF", "还原为 TTF / OTF"),
                            ),
                        ],
                        self.settings.mode,
                        Self::set_mode,
                        cx,
                    ))
                    .child(field(
                        tr(zh, "Parallel tasks", "并行任务"),
                        div()
                            .id("jobs")
                            .role(Role::SpinButton)
                            .aria_label(tr(zh, "Parallel tasks", "并行任务"))
                            .aria_numeric_value(jobs as f64)
                            .aria_min_numeric_value(1.)
                            .aria_max_numeric_value(32.)
                            .h(px(36.))
                            .px_2()
                            .border_1()
                            .border_color(p.border)
                            .rounded(px(6.))
                            .bg(p.surface)
                            .flex()
                            .items_center()
                            .child(div().flex_1().pl_1().child(jobs.to_string()))
                            .child(
                                Button::new("jobs-down")
                                    .small()
                                    .ghost()
                                    .icon(Icon::Minus)
                                    .aria(tr(zh, "Fewer", "减少"))
                                    .disabled(locked || jobs <= 1)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.set_jobs(jobs - 1, cx)
                                    })),
                            )
                            .child(
                                Button::new("jobs-up")
                                    .small()
                                    .ghost()
                                    .icon(Icon::Plus)
                                    .aria(tr(zh, "More", "增加"))
                                    .disabled(locked || jobs >= 32)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.set_jobs(jobs + 1, cx)
                                    })),
                            ),
                    )),
            )
    }

    fn preferences(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let zh = self.zh();
        let (icon, next_theme, theme_hint) = match self.settings.theme.as_str() {
            "light" => (
                Icon::Sun,
                "dark",
                tr(
                    zh,
                    "Light theme · Switch to dark",
                    "当前为浅色，点击切换为深色",
                ),
            ),
            "dark" => (
                Icon::Moon,
                "system",
                tr(
                    zh,
                    "Dark theme · Follow system appearance",
                    "当前为深色，点击切换为跟随系统",
                ),
            ),
            _ => (
                Icon::Monitor,
                "light",
                tr(
                    zh,
                    "System theme · Switch to light",
                    "当前跟随系统，点击切换为浅色",
                ),
            ),
        };
        let language_hint = tr(
            zh,
            "English · Switch to 简体中文",
            "当前为简体中文，点击切换为 English",
        );
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap_1()
            .child(
                Button::new("theme")
                    .ghost()
                    .icon(icon)
                    .aria(theme_hint)
                    .tooltip(theme_hint)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.set_theme(next_theme, window, cx)
                    })),
            )
            .child(
                Button::new("language")
                    .ghost()
                    .icon(Icon::Globe)
                    .aria(language_hint)
                    .tooltip(language_hint)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_language(if zh { "en" } else { "zh-CN" }, cx);
                    })),
            )
    }

    fn banners(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let zh = self.zh();
        let banner = |color: Hsla| {
            div()
                .mx_5()
                .mb_3()
                .px_3()
                .py_2()
                .rounded(px(8.))
                .bg(Palette::tint(color, 0.1))
                .flex()
                .flex_col()
                .gap_2()
                .text_size(px(13.))
        };
        div()
            .flex()
            .flex_col()
            .when_some(self.notice.clone(), |el, notice| {
                el.child(
                    banner(p.danger).child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                Icon::Alert
                                    .svg()
                                    .size(px(14.))
                                    .flex_none()
                                    .text_color(p.danger),
                            )
                            .child(div().flex_1().min_w_0().child(notice))
                            .child(
                                Button::new("dismiss-notice")
                                    .ghost()
                                    .small()
                                    .icon(Icon::Close)
                                    .aria(tr(zh, "Dismiss", "关闭"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.notice = None;
                                        cx.notify();
                                    })),
                            ),
                    ),
                )
            })
            .when(!self.warnings.is_empty(), |el| {
                let open = self.warnings_open;
                el.child(
                    banner(p.warning)
                        .child(
                            div()
                                .id("toggle-warnings")
                                .role(Role::Button)
                                .aria_expanded(open)
                                .flex()
                                .items_center()
                                .gap_2()
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.warnings_open.toggle();
                                    cx.notify();
                                }))
                                .child(
                                    Icon::Alert
                                        .svg()
                                        .size(px(14.))
                                        .flex_none()
                                        .text_color(p.warning),
                                )
                                .child(div().flex_1().min_w_0().child(format!(
                                    "{} {}",
                                    self.warnings.len(),
                                    tr(zh, "items could not be added", "个项目未能加入")
                                )))
                                .child(div().text_xs().text_color(p.muted).child(if open {
                                    tr(zh, "Hide", "收起")
                                } else {
                                    tr(zh, "Show", "查看")
                                })),
                        )
                        .when(open, |el| {
                            el.child(
                                div()
                                    .id("warning-list")
                                    .max_h(px(120.))
                                    .overflow_y_scroll()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .text_xs()
                                    .text_color(p.muted)
                                    .children(self.warnings.iter().map(|w| {
                                        format!("{} — {}", queue::path_text(&w.path), w.message)
                                    })),
                            )
                        }),
                )
            })
    }

    fn empty_state(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let zh = self.zh();
        div()
            .id("empty")
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_1()
            .child(
                div()
                    .text_size(px(15.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(tr(
                        zh,
                        "Drop fonts or folders here",
                        "把字体或文件夹拖到这里",
                    )),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(p.muted)
                    .child("TTF · OTF · WOFF2"),
            )
            .child(
                div()
                    .mt_3()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("empty-files")
                            .icon(Icon::Plus)
                            .label(tr(zh, "Choose fonts", "选择字体"))
                            .on_click(cx.listener(|this, _, _, cx| this.choose(true, false, cx))),
                    )
                    .child(
                        Button::new("empty-folder")
                            .icon(Icon::Folder)
                            .label(tr(zh, "Choose folder", "选择文件夹"))
                            .on_click(cx.listener(|this, _, _, cx| this.choose(false, false, cx))),
                    ),
            )
    }

    fn scroll_geometry(&self) -> Option<ScrollGeometry> {
        let handle = self.list.0.borrow().base_handle.clone();
        let viewport = handle.bounds().size.height;
        let max = handle.max_offset().y;
        if max <= px(0.) || viewport <= px(0.) {
            return None;
        }
        let thumb = (viewport * (viewport / (viewport + max))).max(px(28.));
        let scrolled = (-handle.offset().y).clamp(px(0.), max);
        Some(ScrollGeometry {
            handle,
            max,
            thumb,
            track: viewport - thumb,
            scrolled,
        })
    }

    /// Thin overlay scrollbar for the virtualized list; draggable.
    fn scrollbar(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let p = cx.palette();
        let ScrollGeometry {
            max,
            thumb,
            track,
            scrolled,
            ..
        } = self.scroll_geometry()?;
        let top = track * (scrolled / max);
        let dragging = self.scroll_drag.is_some();
        Some(
            div()
                .id("scroll-thumb")
                .absolute()
                .top(top)
                .right(px(3.))
                .w(px(6.))
                .h(thumb)
                .rounded(px(3.))
                .bg(Palette::tint(p.muted, if dragging { 0.55 } else { 0.3 }))
                .hover(move |s| s.bg(Palette::tint(p.muted, 0.55)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.scroll_drag = Some(ScrollDrag {
                            mouse_y: event.position.y,
                            offset: scrolled,
                        });
                        cx.notify();
                    }),
                ),
        )
    }

    fn drag_scroll(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(drag) = &self.scroll_drag else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            self.scroll_drag = None;
            cx.notify();
            return;
        }
        let Some(ScrollGeometry {
            handle, max, track, ..
        }) = self.scroll_geometry()
        else {
            return;
        };
        if track <= px(0.) {
            return;
        }
        let target =
            (drag.offset + (event.position.y - drag.mouse_y) * (max / track)).clamp(px(0.), max);
        handle.set_offset(point(px(0.), -target));
        cx.notify();
    }

    fn output_shortcut(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let zh = self.zh();
        let p = cx.palette();
        let label = self
            .output_dir
            .as_ref()
            .map(|path| {
                path.file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| queue::path_text(path))
            })
            .unwrap_or_else(|| tr(zh, "Source folder", "源文件所在目录").into());
        let tip = match &self.output_dir {
            Some(path) => format!(
                "{} · {}",
                tr(zh, "Change output folder", "更改输出目录"),
                queue::path_text(path)
            ),
            None => tr(
                zh,
                "Change output folder · Next to source files",
                "更改输出目录 · 源文件旁",
            )
            .into(),
        };
        div()
            .id("output-shortcut")
            .role(Role::Button)
            .aria_label(SharedString::from(tip.clone()))
            .focusable()
            .tab_stop(true)
            .min_w_0()
            .h(px(34.))
            .px_2()
            .gap_2()
            .rounded(px(6.))
            .border_1()
            .border_color(p.border)
            .flex()
            .items_center()
            .cursor_pointer()
            .bg(p.surface)
            .hover(move |s| s.bg(p.hover))
            .focus_visible(move |s| s.border_color(p.accent))
            .tooltip(ui::tooltip(tip))
            .child(
                Icon::Folder
                    .svg()
                    .size(px(15.))
                    .flex_none()
                    .text_color(p.muted),
            )
            .child(
                div()
                    .flex_none()
                    .text_color(p.muted)
                    .child(tr(zh, "Save to", "保存到")),
            )
            .child(div().min_w_0().truncate().child(label))
            .child(
                div()
                    .flex_none()
                    .text_size(px(12.))
                    .text_color(p.accent)
                    .child(tr(zh, "Change…", "更改…")),
            )
            .on_click(cx.listener(|this, _, _, cx| this.choose(false, true, cx)))
    }

    fn result_folder(&self) -> Option<&std::path::Path> {
        let mut outputs = self
            .items
            .iter()
            .filter(|item| matches!(item.status, Status::Succeeded | Status::Skipped))
            .filter_map(|item| item.output.parent());
        let first = outputs.next()?;
        self.output_dir
            .as_deref()
            .or_else(|| outputs.all(|dir| dir == first).then_some(first))
    }

    fn results(&self, summary: &Summary, cx: &mut Context<Self>) -> impl IntoElement {
        let zh = self.zh();
        let p = cx.palette();
        let parts = [
            (summary.succeeded, tr(zh, "converted", "已转换")),
            (summary.skipped, tr(zh, "skipped", "已跳过")),
            (summary.cancelled, tr(zh, "cancelled", "已取消")),
        ]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, label)| format!("{n} {label}"))
        .collect::<Vec<_>>();
        div()
            .h(px(38.))
            .px_4()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .bg(p.surface)
            .border_t_1()
            .border_color(p.border)
            .text_size(px(13.))
            .when(!parts.is_empty(), |el| el.child(parts.join(" · ")))
            .when(summary.failed > 0, |el| {
                el.child(
                    Button::new("filter-failures")
                        .small()
                        .icon(if self.failed_rows.is_some() {
                            Icon::Close
                        } else {
                            Icon::Alert
                        })
                        .label(if self.failed_rows.is_some() {
                            tr(zh, "Show all", "显示全部").to_string()
                        } else {
                            format!("{} {}", summary.failed, tr(zh, "failed", "项失败"))
                        })
                        .tooltip(tr(zh, "Toggle failed files", "筛选失败文件或返回全部"))
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_failures(cx))),
                )
            })
    }

    fn footer(&self, summary: &Summary, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let zh = self.zh();
        let active = self.batch.is_some();
        let cancelling = self.cancelling();
        let done = summary.succeeded + summary.skipped + summary.failed + summary.cancelled;
        let finished = !self.busy() && summary.total > 0 && summary.queued == 0;
        let settings_hint = match self.settings.mode {
            Mode::Auto => tr(
                zh,
                "Conversion settings · Auto detect",
                "转换设置 · 自动识别",
            ),
            Mode::Encode => tr(
                zh,
                "Conversion settings · To WOFF2",
                "转换设置 · 转为 WOFF2",
            ),
            Mode::Decode => tr(
                zh,
                "Conversion settings · Restore TTF / OTF",
                "转换设置 · 还原 TTF / OTF",
            ),
        };
        let mut bar = div()
            .flex_none()
            .h(px(62.))
            .px_4()
            .gap_2()
            .border_t_1()
            .border_color(p.border)
            .bg(p.surface)
            .flex()
            .items_center();
        if active {
            let progress = done as f32 / summary.total.max(1) as f32;
            bar = bar.child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(if cancelling {
                                tr(
                                    zh,
                                    "Finishing active files…",
                                    "正在完成当前文件，后续任务已取消",
                                )
                            } else {
                                tr(zh, "Converting", "正在转换")
                            })
                            .child(format!(
                                "{} {done} / {}",
                                tr(zh, "Processed", "已处理"),
                                summary.total
                            )),
                    )
                    .child(
                        div()
                            .id("progress")
                            .role(Role::ProgressIndicator)
                            .aria_label(tr(zh, "Conversion progress", "转换进度"))
                            .aria_numeric_value((progress * 100.).round() as f64)
                            .h(px(4.))
                            .rounded_full()
                            .bg(p.border)
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(progress))
                                    .rounded_full()
                                    .bg(p.accent),
                            ),
                    ),
            );
        } else {
            bar = bar
                .child(
                    Button::new("inspector-toggle")
                        .ghost()
                        .icon(Icon::Settings)
                        .when(self.inspector_visible, |button| button.secondary())
                        .tooltip(settings_hint)
                        .aria(tr(zh, "Toggle conversion settings", "展开或收起转换设置"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.inspector_visible.toggle();
                            this.expanded_setting = None;
                            cx.notify();
                        })),
                )
                .when(self.settings.existing == Existing::Overwrite, |el| {
                    el.child(
                        div()
                            .flex_none()
                            .text_size(px(12.))
                            .text_color(p.danger)
                            .child(tr(zh, "Overwrite existing", "覆盖同名文件")),
                    )
                })
                .child(self.output_shortcut(cx))
                .when(self.output_dir.is_some(), |el| {
                    el.child(
                        Button::new("reset-output")
                            .small()
                            .ghost()
                            .icon(Icon::Reset)
                            .aria(tr(zh, "Use source folder", "恢复为源文件所在目录"))
                            .tooltip(tr(zh, "Use source folder", "恢复为源文件所在目录"))
                            .on_click(cx.listener(|this, _, _, cx| this.set_output(None, cx))),
                    )
                })
                .child(div().flex_1())
                .when(self.scan.is_some(), |el| {
                    el.child(div().text_xs().text_color(p.muted).child(tr(
                        zh,
                        "Scanning…",
                        "正在查找…",
                    )))
                });
        }
        let action = if active {
            Some(
                Button::new("cancel")
                    .icon(Icon::Stop)
                    .label(if cancelling {
                        tr(zh, "Cancelling…", "正在取消…")
                    } else {
                        tr(zh, "Cancel", "取消转换")
                    })
                    .disabled(cancelling)
                    .tooltip("Esc")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.cancel();
                        cx.notify();
                    })),
            )
        } else if finished {
            self.result_folder().map(|dir| {
                let dir = dir.to_owned();
                Button::new("open-results")
                    .icon(Icon::Folder)
                    .label(tr(zh, "Open output folder", "打开输出目录"))
                    .on_click(move |_, _, cx| cx.open_with_system(&dir))
            })
        } else if summary.total > 0 {
            Some(
                Button::new("start")
                    .primary()
                    .label(tr(zh, "Start conversion", "开始转换"))
                    .tooltip("Ctrl+Enter")
                    .disabled(self.busy() || summary.queued == 0)
                    .on_click(cx.listener(|this, _, _, cx| this.begin(cx))),
            )
        } else {
            None
        };
        div()
            .flex_none()
            .flex()
            .flex_col()
            .when(finished, |el| el.child(self.results(summary, cx)))
            .child(
                bar.child(self.preferences(cx))
                    .when_some(action, |el, button| {
                        el.child(div().w(px(155.)).flex_none().child(button.wide()))
                    }),
            )
    }
}

impl Render for Workbench {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let viewport = window.viewport_size().width;
        let width = (viewport * 0.33).clamp(px(212.), px(340.));
        let visible = self.inspector_visible && self.batch.is_none();
        let compact = visible && viewport - width < px(530.);
        let summary = Summary::from_items(&self.items);
        let common = self
            .items
            .first()
            .map(|item| item.output_format)
            .filter(|format| self.items.iter().all(|item| item.output_format == *format));
        let row_layout = queue::RowLayout {
            compact,
            common: common.is_some(),
            status: self.batch.is_some() || summary.total != summary.queued,
            dense: common.is_some()
                && self.duplicate_names.is_empty()
                && !compact
                && summary.total == summary.queued,
        };
        let list = if !self.items.is_empty() {
            div()
                .relative()
                .size_full()
                .child(
                    uniform_list(
                        "queue-rows",
                        self.visible_count(),
                        cx.processor(move |this, range, _, cx| {
                            this.render_rows(range, row_layout, cx)
                        }),
                    )
                    .track_scroll(&self.list)
                    .size_full(),
                )
                .children(self.scrollbar(cx))
                .into_any_element()
        } else if self.scan.is_some() {
            div().into_any_element()
        } else {
            self.empty_state(cx).into_any_element()
        };
        div()
            .id("workbench")
            .key_context("Workbench")
            .track_focus(&self.focus)
            .role(Role::Application)
            .aria_label("Font Converter")
            .when(cfg!(target_os = "windows"), |el| {
                el.font_family(if self.zh() {
                    "Microsoft YaHei UI"
                } else {
                    "Segoe UI"
                })
            })
            .size_full()
            .flex()
            .flex_col()
            .bg(p.background)
            .text_color(p.text)
            .text_size(px(14.))
            .on_action(cx.listener(|this, _: &AddFiles, _, cx| this.choose(true, false, cx)))
            .on_action(cx.listener(|this, _: &AddFolder, _, cx| this.choose(false, false, cx)))
            .on_action(cx.listener(|this, _: &Begin, _, cx| this.begin(cx)))
            .on_action(cx.listener(|this, _: &CancelBatch, _, cx| {
                if this.batch.is_some() {
                    this.cancel();
                } else if this.toolbar_menu.take().is_none()
                    && this.expanded_setting.take().is_none()
                {
                    this.inspector_visible = false;
                }
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &SelectPrevious, _, cx| this.step_selection(-1, cx)))
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| this.step_selection(1, cx)))
            .on_action(cx.listener(|this, _: &SelectFirst, _, cx| this.select(0, cx)))
            .on_action(cx.listener(|this, _: &SelectLast, _, cx| this.select(usize::MAX, cx)))
            .on_action(cx.listener(|this, _: &RevealSelected, _, cx| this.reveal_selected(cx)))
            .on_action(cx.listener(|this, _: &RemoveSelected, _, cx| {
                if let Some(index) = this.selected {
                    this.remove(index, cx);
                }
            }))
            .on_action(cx.listener(|_, _: &FocusNext, window, cx| window.focus_next(cx)))
            .on_action(cx.listener(|_, _: &FocusPrevious, window, cx| window.focus_prev(cx)))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.add(paths.paths().to_vec(), cx)
            }))
            .on_mouse_move(
                cx.listener(|this, event: &MouseMoveEvent, _, cx| this.drag_scroll(event, cx)),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.scroll_drag.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .bg(p.surface)
                            .child(self.toolbar(summary.total, common, cx))
                            .child(self.banners(cx))
                            .when(row_layout.status && summary.total > 0, |el| {
                                el.child(queue::header(self.zh(), compact, &p))
                            })
                            .child(
                                div()
                                    .id("queue")
                                    .flex_1()
                                    .min_h_0()
                                    .overflow_hidden()
                                    .when(self.batch.is_none(), |el| {
                                        el.drag_over::<ExternalPaths>(move |style, _, _, _| {
                                            style.bg(p.accent_soft)
                                        })
                                    })
                                    .child(list),
                            ),
                    )
                    .when(visible, |el| el.child(self.inspector(width, cx))),
            )
            .child(self.footer(&summary, cx))
    }
}
