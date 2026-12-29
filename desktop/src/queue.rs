use crate::{
    Workbench,
    icons::Icon,
    settings::tr,
    theme::{ActivePalette, Palette},
    ui,
};
use font_converter_engine::{ErrorCode, Item, Status};
use gpui::{prelude::*, *};
use std::ops::Range;

pub const ROW_HEIGHT: f32 = 66.;

pub fn status(zh: bool, value: Status) -> &'static str {
    match value {
        Status::Queued => tr(zh, "Waiting", "等待中"),
        Status::Running => tr(zh, "Converting", "转换中"),
        Status::Succeeded => tr(zh, "Done", "已完成"),
        Status::Skipped => tr(zh, "Skipped", "已跳过"),
        Status::Failed => tr(zh, "Failed", "失败"),
        Status::Cancelled => tr(zh, "Cancelled", "已取消"),
    }
}
fn failure_reason(zh: bool, code: ErrorCode) -> &'static str {
    match code {
        ErrorCode::InputNotFound => tr(zh, "Source file missing", "找不到源文件"),
        ErrorCode::InputUnreadable => tr(zh, "Cannot read font", "无法读取字体"),
        ErrorCode::InvalidFont => tr(zh, "Invalid font data", "字体数据无效"),
        ErrorCode::UnsupportedFormat => tr(zh, "Unsupported format", "不支持此格式"),
        ErrorCode::InputTooLarge => tr(zh, "Font is too large", "字体文件过大"),
        ErrorCode::OutputExists => tr(zh, "Output already exists", "输出文件已存在"),
        ErrorCode::OutputConflict => tr(zh, "Output path conflict", "输出路径冲突"),
        ErrorCode::OutputUnwritable => tr(zh, "Cannot write output", "无法写入输出文件"),
        ErrorCode::ConversionFailed => tr(zh, "Codec error", "编解码失败"),
        ErrorCode::Cancelled => tr(zh, "Cancelled", "已取消"),
    }
}

pub fn size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KiB", bytes as f64 / 1024.)
    } else {
        format!("{:.1} MiB", bytes as f64 / 1048576.)
    }
}
pub fn path_text(path: &std::path::Path) -> String {
    let text = path.to_string_lossy();
    if cfg!(windows) {
        if let Some(unc) = text.strip_prefix(r"\\?\UNC\") {
            return format!(r"\\{unc}");
        }
        text.trim_prefix(r"\\?\").to_owned()
    } else {
        text.into_owned()
    }
}
fn file_name(item: &Item) -> String {
    item.input
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// Status is represented by both a mark and a localized label.
fn mark(value: Status, p: &Palette) -> AnyElement {
    let icon = |icon: Icon, color: Hsla| {
        icon.svg()
            .size(px(15.))
            .text_color(color)
            .into_any_element()
    };
    match value {
        Status::Queued => div()
            .size(px(12.))
            .rounded_full()
            .border_1()
            .border_color(p.faint)
            .into_any_element(),
        Status::Running => div()
            .size(px(12.))
            .rounded_full()
            .border_2()
            .border_color(Palette::tint(p.accent, 0.35))
            .flex()
            .items_center()
            .justify_center()
            .child(div().size(px(4.)).rounded_full().bg(p.accent))
            .into_any_element(),
        Status::Succeeded => icon(Icon::Check, p.success),
        Status::Failed => icon(Icon::Alert, p.danger),
        Status::Skipped => icon(Icon::Minus, p.warning),
        Status::Cancelled => icon(Icon::Minus, p.faint),
    }
}

const SIZE_WIDTH: f32 = 152.;
const STATUS_WIDTH: f32 = 130.;
const COMPACT_STATUS_WIDTH: f32 = 78.;

pub fn header(zh: bool, compact: bool, p: &Palette) -> Div {
    div()
        .h(px(31.))
        .flex_none()
        .px_4()
        .flex()
        .items_center()
        .gap_3()
        .border_b_1()
        .border_color(p.border)
        .text_xs()
        .text_color(p.muted)
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(tr(zh, "File name", "文件名")),
        )
        .when(!compact, |el| {
            el.child(div().w(px(SIZE_WIDTH)).child(tr(zh, "Size", "大小")))
        })
        .child(
            div()
                .w(px(if compact {
                    COMPACT_STATUS_WIDTH
                } else {
                    STATUS_WIDTH
                }))
                .child(tr(zh, "Status", "状态")),
        )
}

#[derive(Clone, Copy)]
pub(crate) struct RowLayout {
    pub compact: bool,
    pub common: bool,
    pub status: bool,
    pub dense: bool,
}

impl Workbench {
    pub(crate) fn render_rows(
        &mut self,
        range: Range<usize>,
        layout: RowLayout,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        #[cfg(test)]
        self.rendered_rows
            .set(self.rendered_rows.get() + range.len());
        let p = cx.palette();
        let zh = self.zh();
        let locked = self.batch.is_some();
        let compact = layout.compact;
        let status_width = if !layout.status {
            0.
        } else if compact {
            COMPACT_STATUS_WIDTH
        } else {
            STATUS_WIDTH
        };
        range
            .filter_map(|slot| {
                let ix = self.item_index(slot);
                let item = self.items.get(ix)?;
                let selected = self.selected == Some(ix);
                let formats = format!(
                    "{} → {}",
                    item.input_format.extension().to_uppercase(),
                    item.output_format.extension().to_uppercase()
                );
                let bytes = match item.output_bytes {
                    Some(out) if item.status == Status::Succeeded => {
                        format!("{} → {}", size(item.input_bytes), size(out))
                    }
                    _ => size(item.input_bytes),
                };
                let parent = item
                    .input
                    .file_name()
                    .filter(|name| self.duplicate_names.contains(*name))
                    .and_then(|_| item.input.parent())
                    .map(path_text);
                let subtitle = [
                    (!layout.common).then_some(formats),
                    parent,
                    compact.then(|| bytes.clone()),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · ");
                let color = match item.status {
                    Status::Failed => p.danger,
                    Status::Succeeded => p.success,
                    Status::Running => p.accent,
                    _ => p.muted,
                };
                let reason = match item.status {
                    Status::Skipped => {
                        Some(tr(zh, "Output already exists", "输出文件已存在").to_owned())
                    }
                    Status::Failed => item
                        .error_code
                        .map(|code| failure_reason(zh, code).to_owned())
                        .or_else(|| item.message.clone()),
                    _ => None,
                };
                let tip = match &item.message {
                    Some(message) => format!("{}\n{message}", path_text(&item.input)),
                    None => path_text(&item.input),
                };
                Some(
                    div()
                        .id(("row", ix))
                        .group("row")
                        .role(Role::Row)
                        .aria_label(SharedString::from(format!(
                            "{}, {}",
                            file_name(item),
                            status(zh, item.status)
                        )))
                        .aria_selected(selected)
                        .relative()
                        .h(px(if layout.dense { 48. } else { ROW_HEIGHT }))
                        .w_full()
                        .px_4()
                        .flex()
                        .items_center()
                        .gap_3()
                        .border_b_1()
                        .border_color(Palette::tint(p.border, 0.6))
                        .when_else(
                            selected,
                            |el| el.bg(p.selected),
                            |el| el.hover(move |s| s.bg(p.hover)),
                        )
                        .tooltip(ui::tooltip(tip))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            window.focus(&this.focus, cx);
                            this.select(slot, cx);
                        }))
                        .when(item.status == Status::Running && !selected, |el| {
                            el.bg(p.accent_soft)
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    Icon::FontFile
                                        .svg()
                                        .size(px(25.))
                                        .flex_none()
                                        .text_color(p.muted),
                                )
                                .child(
                                    div()
                                        .min_w_0()
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .gap(px(3.))
                                        .child(
                                            div()
                                                .truncate()
                                                .text_size(px(16.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(file_name(item)),
                                        )
                                        .when(!subtitle.is_empty(), |el| {
                                            el.child(
                                                div()
                                                    .truncate()
                                                    .text_size(px(13.))
                                                    .text_color(p.muted)
                                                    .child(subtitle),
                                            )
                                        }),
                                ),
                        )
                        .when(!compact, |el| {
                            el.child(
                                div()
                                    .w(px(SIZE_WIDTH))
                                    .flex_none()
                                    .text_size(px(13.5))
                                    .text_color(p.muted)
                                    .when(!layout.status, |el| el.text_right())
                                    .child(bytes),
                            )
                        })
                        .when(layout.status, |el| {
                            el.child(
                                div()
                                    .w(px(status_width))
                                    .flex_none()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .text_color(color)
                                            .text_size(px(14.))
                                            .child(mark(item.status, &p))
                                            .child(status(zh, item.status)),
                                    )
                                    .when_some(reason, |el, text| {
                                        el.child(
                                            div()
                                                .truncate()
                                                .text_xs()
                                                .text_color(color)
                                                .child(text),
                                        )
                                    }),
                            )
                        })
                        // Hover actions occupy the trailing edge of the name column.
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .right(px(
                                    status_width + if compact { 24. } else { SIZE_WIDTH + 36. }
                                ))
                                .bg(p.hover)
                                .pl_1()
                                .pr_2()
                                .flex()
                                .items_center()
                                .gap_1()
                                .invisible()
                                .group_hover("row", |s| s.visible())
                                .child(
                                    ui::Button::new(("reveal", ix))
                                        .ghost()
                                        .small()
                                        .icon(Icon::Reveal)
                                        .aria(tr(zh, "Show in folder", "打开所在位置"))
                                        .tooltip(tr(
                                            zh,
                                            "Show in folder · Ctrl+R",
                                            "打开所在位置 · Ctrl+R",
                                        ))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.selected = Some(ix);
                                            this.reveal_selected(cx);
                                        })),
                                )
                                .when(!locked, |el| {
                                    el.child(
                                        ui::Button::new(("remove", ix))
                                            .ghost()
                                            .small()
                                            .icon(Icon::Close)
                                            .aria(tr(zh, "Remove", "移除"))
                                            .tooltip(tr(zh, "Remove · Delete", "移除 · Delete"))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.remove(ix, cx)
                                            })),
                                    )
                                }),
                        )
                        .into_any_element(),
                )
            })
            .collect()
    }
}
