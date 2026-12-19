use super::ListRow;
use crate::primitives::controls::CommandOptionLook;
use crate::primitives::theme_bridge::hsla;
use crate::primitives::tokens::{space, type_size};
use crate::scale::px;
use gpui::{AnyElement, Div, ElementId, SharedString, Stateful, div, prelude::*};

pub const ROW_HEIGHT: f32 = 36.0;
pub const ROW_GAP_Y: f32 = space::XXS;
pub const ROW_PITCH: f32 = ROW_HEIGHT + 2.0 * ROW_GAP_Y;
pub const ROW_PAD_X: f32 = 13.0;
pub const ROW_GAP: f32 = 11.0;
pub const ROW_ICON_BOX: f32 = 16.0;

pub(crate) struct SuggestionRow {
    pub leading: AnyElement,
    pub title: String,
    pub detail: Option<String>,
    pub hint: Option<String>,
    pub selected: bool,
}

impl SuggestionRow {
    pub fn build(self, id: impl Into<ElementId>, index: usize, look: &crate::look::Look) -> Stateful<Div> {
    let Self { leading, title, detail, hint, selected } = self;
    let p = &look.p;
    let selected_fill = hsla(look.theme.command_bar_selected());
    let spoken = match &detail {
        Some(accessory) => format!("{title} \u{2014} {accessory}"),
        None => title.clone(),
    };
    let parsed_hint = hint.map(|hint| {
        match hint
            .strip_suffix("  \u{21e5}")
            .or_else(|| hint.strip_suffix('\u{21e5}'))
        {
            Some(prefix) => (prefix.trim_end().to_owned(), true),
            None => (hint, false),
        }
    });
    let spoken = match &parsed_hint {
        Some((label, true)) => format!("{spoken} \u{2014} {label}, Press Tab"),
        Some((label, false)) => format!("{spoken} \u{2014} {label}"),
        None => spoken,
    };
    ListRow::command_option_with(
        id,
        crate::i18n::shared(spoken.into()),
        selected,
        CommandOptionLook {
            fill: selected_fill,
            hover: p.command_hover,
            inset: ROW_PAD_X,
            gap: ROW_GAP,
        },
    )
    .h(px(ROW_HEIGHT))
    .child(div().flex_none().size(px(ROW_ICON_BOX)).flex().items_center().justify_center()
        .debug_selector(move || format!("suggestion-icon-{index}")).child(leading))
    .child(row_title(p, index, title, detail))
    .child(div().flex_1())
    .when_some(parsed_hint, |this, (label, has_tab)| {
        this.child(
            div()
                .debug_selector(move || format!("suggestion-hint-{index}"))
                .flex()
                .items_center()
                .gap(px(space::XS))
                .flex_shrink(1.0)
                .min_w_0()
                .max_w(px(180.))
                .text_size(px(type_size::small()))
                .text_color(p.text_tertiary)
                .child(
                    crate::primitives::fade_label::fade_label(
                        label,
                        p.text_tertiary,
                        type_size::small(),
                    )
                    .hug(),
                )
                .when(has_tab, |this| {
                    this.child(
                        div()
                            .flex_none()
                            .child(SharedString::new_static("\u{21e5}")),
                    )
                }),
        )
    })
    }
}

fn row_title(p: &crate::look::Palette, index: usize, title: String, accessory: Option<String>) -> AnyElement {
    div()
        .debug_selector(move || format!("suggestion-title-{index}"))
        .flex_shrink(1.)
        .min_w_0()
        .overflow_hidden()
        .flex()
        .items_center()
        .whitespace_nowrap()
        .text_size(px(type_size::title()))
        .child(
            div()
                .flex_shrink(0.)
                .max_w_full()
                .truncate()
                .text_color(p.text)
                .child(SharedString::from(title)),
        )
        .when_some(accessory, |this, accessory| {
            this.child(
                div()
                    .flex_shrink(1.)
                    .min_w_0()
                    .truncate()
                    .text_color(p.text_secondary)
                    .child(SharedString::from(format!(" — {accessory}"))),
            )
        })
        .into_any_element()
}

