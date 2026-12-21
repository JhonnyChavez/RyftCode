//! Centralized visual tokens for the native G1 workspace.
//!
//! ANSI colors remain owned by the terminal emulator. These constants only style
//! RyftCode chrome and preserve the approved dark, compact visual identity.

use std::borrow::Cow;

use gpui::{
    AnyView, App, AppContext, AssetSource, Div, InteractiveElement, IntoElement, ParentElement,
    Pixels, Render, Result, SharedString, Stateful, StatefulInteractiveElement, Styled, Svg,
    Window, div, px, rgb, svg,
};

pub(super) const BACKGROUND: u32 = 0x0b0b0b;
pub(super) const TERMINAL_BACKGROUND: u32 = 0x080808;
pub(super) const SIDEBAR: u32 = 0x101010;
pub(super) const SURFACE: u32 = 0x171717;
pub(super) const RAISED: u32 = 0x202020;
pub(super) const HOVER: u32 = 0x292929;
pub(super) const BORDER: u32 = 0x2b2b2b;
pub(super) const BORDER_STRONG: u32 = 0x3a3a3a;
pub(super) const TEXT: u32 = 0xfafafa;
pub(super) const MUTED: u32 = 0xa3a3a3;
pub(super) const ACCENT: u32 = 0xff5722;
pub(super) const ACCENT_HOVER: u32 = 0xff7043;
pub(super) const WAITING: u32 = 0xf59e0b;
pub(super) const SUCCESS: u32 = 0x22c55e;
pub(super) const ERROR: u32 = 0xef4444;

pub(super) const UI_SIZE: Pixels = px(13.);
pub(super) const AUXILIARY_SIZE: Pixels = px(12.);
pub(super) const TERMINAL_SIZE: Pixels = px(14.);
pub(super) const TERMINAL_LINE_HEIGHT: Pixels = px(18.);
pub(super) const TITLEBAR_HEIGHT: Pixels = px(40.);
pub(super) const STATUSBAR_HEIGHT: Pixels = px(26.);
pub(super) const PANE_HEADER_HEIGHT: Pixels = px(27.);
pub(super) const DIVIDER_HIT_SIZE: Pixels = px(5.);
pub(super) const CODING_PANE_GAP: Pixels = px(8.);
pub(super) const SIDEBAR_WIDTH: Pixels = px(248.);
pub(super) const SIDEBAR_MIN_WIDTH: Pixels = px(200.);
pub(super) const SIDEBAR_MAX_WIDTH: Pixels = px(340.);
pub(super) const ACTIVITY_WIDTH: Pixels = px(44.);
pub(super) const SELECTED: u32 = 0x343434;
pub(super) const ACCENT_PRESSED: u32 = 0xe64a19;
pub(super) const HOME_CANVAS: u32 = BACKGROUND;
pub(super) const COMPOSER: u32 = SURFACE;
pub(super) const SHELL_CONTROL: u32 = 0x242424;
pub(super) const SHELL_SELECTED: u32 = SELECTED;
pub(super) const PLACEHOLDER: u32 = 0x858585;
pub(super) const TAB_SELECTED: u32 = SELECTED;
pub(super) const WORDMARK: u32 = 0x191919;

macro_rules! brand_assets {
    ($($file:literal),+ $(,)?) => {
        const BRAND_ASSETS: &[(&str, &[u8])] = &[
            $(($file, include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/brand/", $file)))),+
        ];
    };
}

brand_assets!(
    "ryftcode-mark.svg",
    "ryftcode-wordmark-muted.svg",
    "arrow-up.svg",
    "menu.svg",
    "plus.svg",
    "terminal.svg",
    "split-right.svg",
    "split-down.svg",
    "maximize.svg",
    "restore.svg",
    "close.svg",
    "move-tab.svg",
    "chevron-left.svg",
    "chevron-right.svg",
    "chevron-down.svg",
    "sidebar.svg",
    "more.svg",
    "cli.svg",
    "stop.svg",
    "rename.svg",
    "home.svg",
    "hub-grid.svg",
    "minimize.svg",
    "search.svg",
    "refresh.svg",
    "copy.svg",
    "projects.svg",
    "settings.svg",
    "archive.svg",
);

pub(super) struct BrandAssets;

impl AssetSource for BrandAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(path.strip_prefix("brand/").and_then(|name| {
            BRAND_ASSETS
                .iter()
                .find(|(asset, _)| *asset == name)
                .map(|(_, bytes)| Cow::Borrowed(*bytes))
        }))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(if path == "brand" {
            BRAND_ASSETS
                .iter()
                .map(|(name, _)| SharedString::from(*name))
                .collect()
        } else {
            Vec::new()
        })
    }
}

pub(super) fn icon(asset: &'static str, color: u32) -> Svg {
    svg()
        .path(format!("brand/{asset}.svg"))
        .size(px(15.))
        .flex_shrink_0()
        .text_color(rgb(color))
}

struct Tooltip(SharedString);

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(380.))
            .border_1()
            .border_color(rgb(BORDER_STRONG))
            .rounded_sm()
            .bg(rgb(RAISED))
            .text_color(rgb(TEXT))
            .text_size(AUXILIARY_SIZE)
            .px_2()
            .py_1()
            .child(self.0.clone())
    }
}

pub(super) fn tooltip(
    text: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_, cx| cx.new(|_| Tooltip(text.clone())).into()
}

pub(super) fn icon_button(
    id: impl Into<gpui::ElementId>,
    asset: &'static str,
    label: &'static str,
) -> Stateful<Div> {
    div()
        .id(id)
        .tab_index(0)
        .size(px(25.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_sm()
        .cursor_pointer()
        .hover(|style| style.bg(rgb(HOVER)))
        .focus(|style| style.bg(rgb(RAISED)).border_1().border_color(rgb(ACCENT)))
        .active(|style| style.bg(rgb(SELECTED)))
        .tooltip(tooltip(label))
        .child(icon(asset, MUTED))
}
