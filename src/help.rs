//! Help & shortcuts and About dialogs, plus the ZView GUI brand mark.

use crate::theme::palette;
use gpui_kit::component::link::Link;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{
    Icon, IconName, Sizable, StyledExt, WindowExt,
    button::{Button, ButtonVariants},
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

/// One brand artwork file and its intrinsic width / height ratio.
pub(crate) struct Artwork {
    pub name: &'static str,
    pub svg: &'static [u8],
    pub aspect: f32,
}

/* Official brand artwork, tidied from the designer's SVG exports. Dark
 * surfaces use the white/silver set, light surfaces the violet set. */
/// The full-colour gradient "Z" mark.
pub(crate) const MARK: Artwork = Artwork {
    name: "mark",
    svg: include_bytes!("../assets/brand/zview-mark.svg"),
    aspect: 47.9 / 51.6,
};
/// The silver "Z" mark.
pub(crate) const MARK_SILVER: Artwork = Artwork {
    name: "silver mark",
    svg: include_bytes!("../assets/brand/zview-mark-silver.svg"),
    aspect: 47.9 / 51.6,
};
/// The "Zview by zano" logotype with the Z on the right: white text and
/// silver Z, or violet text and gradient Z.
pub(crate) const LOGO_WHITE: Artwork = Artwork {
    name: "white logo",
    svg: include_bytes!("../assets/brand/zview-logo-white.svg"),
    aspect: 756. / 230.,
};
pub(crate) const LOGO_VIOLET: Artwork = Artwork {
    name: "violet logo",
    svg: include_bytes!("../assets/brand/zview-logo-violet.svg"),
    aspect: 756. / 230.,
};
/// The "Zview by zano" wordmark without the Z, in white or violet.
pub(crate) const WORDMARK_WHITE: Artwork = Artwork {
    name: "white wordmark",
    svg: include_bytes!("../assets/brand/zview-wordmark-white.svg"),
    aspect: 543. / 198.,
};
pub(crate) const WORDMARK_VIOLET: Artwork = Artwork {
    name: "violet wordmark",
    svg: include_bytes!("../assets/brand/zview-wordmark-violet.svg"),
    aspect: 543. / 198.,
};
/// Zano Systems' logo tile: the brand PNG wrapped in an SVG so it is
/// resampled by the same exact-size path as the rest of the artwork.
pub(crate) const ZANO_LOGO: Artwork = Artwork {
    name: "zano logo",
    svg: include_bytes!("../assets/brand/zano-logo.svg"),
    aspect: 1.,
};
#[cfg(test)]
pub(crate) const ARTWORK: [&Artwork; 7] = [
    &MARK,
    &MARK_SILVER,
    &LOGO_WHITE,
    &LOGO_VIOLET,
    &WORDMARK_WHITE,
    &WORDMARK_VIOLET,
    &ZANO_LOGO,
];

/// Pick the artwork variant that reads on the active appearance's surfaces.
fn for_appearance(dark: &'static Artwork, light: &'static Artwork) -> &'static Artwork {
    if crate::theme::appearance().is_dark() {
        dark
    } else {
        light
    }
}

/* gpui samples images bilinearly from a single mip level, so a raster much
 * larger than its on-screen size aliases (jagged edges) when scaled down.
 * Brand artwork is therefore rasterized at exactly its device-pixel width
 * for the window's scale factor. Rasterizing runs on gpui's background
 * executor through the asset cache, which also keeps one texture per
 * artwork and width. */

/// Asset-cache key: one artwork at one device width.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct BrandRasterKey {
    name: &'static str,
    svg: &'static [u8],
    device_width: u32,
}

enum BrandRaster {}

impl Asset for BrandRaster {
    type Source = BrandRasterKey;
    type Output = Result<Arc<RenderImage>, ImageCacheError>;

    fn load(
        key: Self::Source,
        cx: &mut App,
    ) -> impl std::future::Future<Output = Self::Output> + Send + 'static {
        let renderer = cx.svg_renderer();
        async move { raster(key.svg, key.device_width, &renderer) }
    }
}

/// Rasterize `svg` at `device_width` device pixels (aspect preserved).
pub(crate) fn raster(
    svg: &[u8],
    device_width: u32,
    renderer: &SvgRenderer,
) -> Result<Arc<RenderImage>, ImageCacheError> {
    let parsed = renderer.parse_svg(svg)?;
    let width = DevicePixels(device_width as i32);
    Ok(renderer.render_parsed(&parsed, SvgSize::Size(size(width, width)))?)
}

/// Brand artwork fitted into `width` x `height` without distortion, rendered
/// pixel-exact for the window's scale factor.
fn brand_image(art: &'static Artwork, width: Pixels, height: Pixels) -> Img {
    let fitted = width.min(height * art.aspect);
    img(ImageSource::Custom(Arc::new(move |window, cx| {
        let key = BrandRasterKey {
            name: art.name,
            svg: art.svg,
            device_width: (f32::from(fitted) * window.scale_factor()).round().max(1.) as u32,
        };
        window.use_asset::<BrandRaster>(&key, cx)
    })))
    .w(width)
    .h(height)
    .flex_shrink_0()
    .object_fit(ObjectFit::Contain)
}

pub(crate) const ZANO_GITHUB: &str = "https://github.com/zano-systems";
pub(crate) const ZANO_WEBSITE: &str = "https://zano.systems/";
const SOURCE: &str = "https://github.com/zano-systems/zview-gui";
const ZVIEW: &str = "https://github.com/wkhadgar/zview";

/// Key tokens drawn as the chart's own button icons instead of text.
const RESET_ICON: &str = "icon:reset";
const FIT_ICON: &str = "icon:fit";

/// One shortcut row: the keys (or gesture) and what they do.
pub(crate) struct Shortcut {
    pub keys: &'static [&'static str],
    pub action: &'static str,
}

/// Shortcut groups shown in Help, matching the bindings in `bind_keys` and
/// the chart and strip-map handlers.
pub(crate) const SHORTCUTS: &[(&str, &[Shortcut])] = &[
    (
        "Overview",
        &[
            Shortcut {
                keys: &["↑", "↓"],
                action: "Select a thread in the table",
            },
            Shortcut {
                keys: &["Enter"],
                action: "Open the selected thread",
            },
        ],
    ),
    (
        "Kernel objects",
        &[
            Shortcut {
                keys: &["Tab", "Shift Tab"],
                action: "Move focus between rows",
            },
            Shortcut {
                keys: &["Enter"],
                action: "Open the focused object",
            },
        ],
    ),
    (
        "Details",
        &[Shortcut {
            keys: &["Esc"],
            action: "Back to Overview or Kernel objects",
        }],
    ),
    (
        "Charts",
        &[
            Shortcut {
                keys: &["Scroll"],
                action: "Zoom the chart's time window",
            },
            Shortcut {
                keys: &[RESET_ICON],
                action: "Reset to the default window",
            },
            Shortcut {
                keys: &[FIT_ICON],
                action: "Fit the retained history",
            },
        ],
    ),
    (
        "Heap maps and work-queue strips",
        &[
            Shortcut {
                keys: &["←", "→"],
                action: "Step the visible range",
            },
            Shortcut {
                keys: &["Home", "End"],
                action: "Jump to the start or the end",
            },
            Shortcut {
                keys: &["Drag", "Scroll"],
                action: "Pan or zoom the range",
            },
        ],
    ),
];

/// The Guide tab: titled sections of short paragraphs.
pub(crate) fn guide(browser: bool) -> Vec<(&'static str, Vec<&'static str>)> {
    let sources = if browser {
        vec![
            "Native and web share the same Rust/GPUI UI foundation and required Python adapter for Live and Replay.",
            "Use the sidebar Configure session controls to connect Live or replay a ZView recording with its matching ELF or build. File paths are local to the adapter and constrained by its data root.",
            "Start the browser through just web-gui, zview-gui, or west zview-gui. An unavailable adapter is reported in the UI and retried; session controls remain accessible.",
        ]
    } else {
        vec![
            "Native and web share the same Rust/GPUI UI foundation, Python adapter, and sidebar Configure session controls for Live and Replay. Select the adapter environment with --python or ZVIEW_GUI_PYTHON.",
            "The Python adapter is required for all native sessions. Replay reads recordings generated by ZView and needs their matching ELF or build. Missing adapter dependencies are reported as errors.",
            "Use Configure session to open a recording through Replay. Disconnect stops Live acquisition; Stop decoding stops replay decoding. An externally managed adapter is not stopped when this window closes.",
        ]
    };
    vec![
        ("Data sources", sources),
        (
            "Navigation",
            vec![
                "Click a thread row to open details. Escape or Back to Overview returns without changing session time.",
                "Expand Kernel objects in the sidebar to filter by type; search filters by name/address. Escape and Back return with filters intact.",
                "Breadcrumbs open their named list with search cleared; Kernel objects shows all types. Previous/Next changes the shared snapshot.",
            ],
        ),
        (
            "Reading the views",
            vec![
                "CPU excludes idle. Stack watermark is not total device RAM. Options are raw target flags.",
                "Histories show sampled counts/depth, not individual operations. State bars show counts, occupancy, or lock/busy state—not CPU usage.",
                "Unknown wait queues are labelled unavailable; known empty queues are blank.",
                "Heap maps show captured chunks and relative offsets, not absolute block addresses.",
            ],
        ),
    ]
}

/// The Guide as plain text, for tests.
#[cfg(test)]
pub(crate) fn help_text(browser: bool) -> String {
    guide(browser)
        .into_iter()
        .flat_map(|(_, paragraphs)| paragraphs)
        .collect::<Vec<_>>()
        .join(" ")
}

/// The gradient brand mark, centred in a `size` square.
pub(crate) fn mark(size: Pixels) -> Img {
    brand_image(&MARK, size, size)
}

/// The collapsed sidebar rail mark (silver on dark, gradient on light), in a
/// `size` square.
pub(crate) fn rail_mark(size: Pixels) -> Img {
    brand_image(for_appearance(&MARK_SILVER, &MARK), size, size)
}

/// What the sidebar brand explains on hover.
pub(crate) const BRAND_TAGLINE: &str = "Zephyr runtime inspector";

/// The sidebar brand's hover tooltip: the tagline and the running version.
pub(crate) fn brand_tooltip(window: &mut Window, cx: &mut App) -> AnyView {
    Tooltip::element(|_, _| {
        div()
            .debug_selector(|| "sidebar-brand-tooltip".into())
            .flex()
            .flex_col()
            .gap_0p5()
            .child(BRAND_TAGLINE)
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(palette().muted))
                    .child(format!("Version {}", env!("CARGO_PKG_VERSION"))),
            )
    })
    .build(window, cx)
}

/// The full logotype for the expanded sidebar, at the given width.
pub(crate) fn logo(width: Pixels) -> Img {
    brand_image(
        for_appearance(&LOGO_WHITE, &LOGO_VIOLET),
        width,
        width / LOGO_WHITE.aspect,
    )
}

/// The Z-less wordmark for the About lockup, at the given width.
fn wordmark(width: Pixels) -> Img {
    brand_image(
        for_appearance(&WORDMARK_WHITE, &WORDMARK_VIOLET),
        width,
        width / WORDMARK_WHITE.aspect,
    )
}

/// The Zano Systems logo tile.
fn zano_logo(size: Pixels) -> Img {
    brand_image(&ZANO_LOGO, size, size).rounded(size * 0.23)
}

/// Sidebar attribution, outside the scrolling navigation and session panel.
pub(crate) fn sidebar_backing(
    collapsed: bool,
    focus: &FocusHandle,
    bounds: Rc<Cell<Bounds<Pixels>>>,
) -> AnyElement {
    let focus = focus.clone();
    div()
        .id("sidebar-backing")
        .debug_selector(|| "sidebar-backing".into())
        .track_focus(&focus)
        .tab_stop(true)
        .role(Role::Link)
        .aria_label("Zano company website")
        .w_full()
        .relative()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .py_2()
        .text_xs()
        .text_color(rgb(palette().muted))
        .when(collapsed, |el| {
            el.justify_center()
                .rounded_sm()
                .border_1()
                .border_color(rgba(0))
        })
        .when(!collapsed, |el| {
            el.px_4().border_b_1().border_color(rgb(palette().border))
        })
        .cursor_pointer()
        .hover(|style| style.bg(rgb(palette().surface)))
        .focus_visible(|style| style.border_color(rgb(palette().accent)))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            focus.focus(window, cx)
        })
        .on_click(|_, _, cx| cx.open_url(ZANO_WEBSITE))
        .on_key_down(|event, window, cx| {
            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                window.prevent_default();
                cx.stop_propagation();
                cx.open_url(ZANO_WEBSITE);
            }
        })
        .tooltip(|window, cx| {
            Tooltip::new(format!("Backed by Zano · {ZANO_WEBSITE}")).build(window, cx)
        })
        .child(zano_logo(px(if collapsed { 24. } else { 20. })))
        .when(!collapsed, |el| {
            el.child("Backed by")
                .child(div().text_color(rgb(palette().zano)).child("Zano"))
        })
        .child(
            div()
                .absolute()
                .inset_0()
                .child(canvas(move |rect, _, _| bounds.set(rect), |_, _, _, _| {}).size_full()),
        )
        .into_any_element()
}

/// Shared header actions, with native-safe event handling and keyboard focus.
pub(crate) fn header_actions(
    theme_bounds: Rc<Cell<Bounds<Pixels>>>,
    about_bounds: Rc<Cell<Bounds<Pixels>>>,
    help_bounds: Rc<Cell<Bounds<Pixels>>>,
) -> impl IntoElement {
    // The icon and label name the appearance the click switches to.
    let (theme_icon, theme_label) = if crate::theme::appearance().is_dark() {
        (assets::IconName::Sun, "Switch to light theme")
    } else {
        (assets::IconName::Moon, "Switch to dark theme")
    };
    div()
        .id("header-actions")
        .debug_selector(|| "header-actions".into())
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap_1()
        .pr_2()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            div()
                .debug_selector(|| "header-theme".into())
                .relative()
                .child(
                    Button::new("header-theme")
                        .ghost()
                        .with_size(px(24.))
                        .child(Icon::new(theme_icon).size(px(14.)))
                        .accessibility_label(theme_label)
                        .tooltip(theme_label)
                        .on_click(|_, _, cx| crate::toggle_theme(cx)),
                )
                .child(div().absolute().inset_0().child(
                    canvas(move |rect, _, _| theme_bounds.set(rect), |_, _, _, _| {}).size_full(),
                )),
        )
        .child(
            div()
                .debug_selector(|| "header-about".into())
                .relative()
                .child(
                    Button::new("header-about")
                        .ghost()
                        .with_size(px(24.))
                        .child(Icon::new(IconName::Info).size(px(14.)))
                        .accessibility_label("About ZView")
                        .tooltip("About ZView")
                        .on_click(|_, window, cx| open_about(window, cx)),
                )
                .child(div().absolute().inset_0().child(
                    canvas(move |rect, _, _| about_bounds.set(rect), |_, _, _, _| {}).size_full(),
                )),
        )
        .child(
            div()
                .debug_selector(|| "header-help".into())
                .relative()
                .child(
                    Button::new("header-help")
                        .ghost()
                        .with_size(px(24.))
                        .child(Icon::new(assets::IconName::Keyboard).size(px(14.)))
                        .accessibility_label("Help & shortcuts")
                        .tooltip("Help & shortcuts")
                        .on_click(|_, window, cx| open_help(window, cx)),
                )
                .child(div().absolute().inset_0().child(
                    canvas(move |rect, _, _| help_bounds.set(rect), |_, _, _, _| {}).size_full(),
                )),
        )
}

fn keycap(key: &'static str) -> Div {
    div()
        .px_1p5()
        .min_w(px(22.))
        .flex()
        .justify_center()
        .rounded_sm()
        .border_1()
        .border_color(rgb(palette().border))
        .bg(rgb(palette().surface))
        .text_xs()
        .font_family("JetBrains Mono")
        .map(|el| match key {
            RESET_ICON => el
                .py_0p5()
                .child(Icon::new(assets::IconName::RotateCcw).xsmall()),
            FIT_ICON => el.py_0p5().child(Icon::new(IconName::Maximize).xsmall()),
            _ => el.child(key),
        })
}

fn section_title(title: &'static str) -> Div {
    div()
        .text_xs()
        .font_semibold()
        .text_color(rgb(palette().muted))
        .child(title.to_uppercase())
}

fn shortcuts() -> Div {
    div()
        .flex()
        .flex_col()
        .gap_4()
        .children(SHORTCUTS.iter().map(|(group, rows)| {
            div()
                .flex()
                .flex_col()
                .gap_1p5()
                .child(section_title(group))
                .children(rows.iter().map(|row| {
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .w(px(130.))
                                .flex_shrink_0()
                                .flex()
                                .gap_1()
                                .children(row.keys.iter().map(|key| keycap(key))),
                        )
                        .child(div().text_sm().child(row.action))
                }))
        }))
}

fn guide_view(browser: bool) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_4()
        .children(guide(browser).into_iter().map(|(title, paragraphs)| {
            div()
                .flex()
                .flex_col()
                .gap_1p5()
                .child(section_title(title))
                .children(
                    paragraphs
                        .into_iter()
                        .map(|text| div().text_sm().child(text)),
                )
        }))
}

/// Opens Help & shortcuts: Shortcuts and Guide tabs.
pub(crate) fn open_help(window: &mut Window, cx: &mut App) {
    let browser = cfg!(target_family = "wasm");
    let tab = Rc::new(Cell::new(0usize));
    window.open_dialog(cx, move |dialog, _, _| {
        let selected = tab.get();
        let tab = tab.clone();
        dialog.title("Help & shortcuts").w(px(620.)).child(
            div()
                .debug_selector(|| "help-dialog-content".into())
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    TabBar::new("help-tabs")
                        .underline()
                        .selected_index(selected)
                        .child(Tab::new().label("Shortcuts"))
                        .child(Tab::new().label("Guide"))
                        .on_click(move |index, window, _| {
                            tab.set(*index);
                            window.refresh();
                        }),
                )
                .child(
                    div()
                        .id("help-body")
                        .max_h(px(540.))
                        .overflow_y_scroll()
                        .pr_2()
                        .map(|el| {
                            if selected == 0 {
                                el.child(shortcuts())
                            } else {
                                el.child(guide_view(browser))
                            }
                        }),
                ),
        )
    });
}

fn link_row(
    id: &'static str,
    icon: assets::IconName,
    label: &'static str,
    href: &'static str,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .text_sm()
        .child(Icon::new(icon).text_color(rgb(palette().muted)))
        .child(Link::new(id).href(href).child(label))
}

/// Opens About: version, Zano Systems backing, project links and license.
pub(crate) fn open_about(window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, |dialog, _, _| {
        dialog.title("About").w(px(480.)).child(
            div()
                .debug_selector(|| "about-dialog-content".into())
                .flex()
                .flex_col()
                .gap_5()
                .child(
                    div()
                        .debug_selector(|| "about-brand".into())
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_3()
                        .child(mark(px(64.)).debug_selector(|| "about-brand-mark".into()))
                        .child(wordmark(px(150.)).debug_selector(|| "about-brand-wordmark".into()))
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(palette().muted))
                                .child(format!(
                                    "ZView GUI · Version {}",
                                    env!("CARGO_PKG_VERSION")
                                )),
                        ),
                )
                .child(div().text_sm().child(
                    "Browser and desktop frontend for ZView, the Zephyr RTOS runtime visualizer.",
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_3()
                        .rounded_md()
                        .border_1()
                        .border_color(rgb(palette().border))
                        .bg(rgb(palette().surface))
                        .child(section_title("Backed by"))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(zano_logo(px(48.)))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_0p5()
                                        .child(div().font_semibold().child("Zano Systems"))
                                        .child(
                                            div().text_sm().text_color(rgb(palette().muted)).child(
                                                "Zephyr® expertise. Built into your product.",
                                            ),
                                        ),
                                ),
                        )
                        .child(link_row(
                            "about-zano-github",
                            assets::IconName::Github,
                            "github.com/zano-systems",
                            ZANO_GITHUB,
                        ))
                        .child(link_row(
                            "about-zano-site",
                            assets::IconName::Globe,
                            "zano.systems",
                            ZANO_WEBSITE,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(link_row(
                            "about-source",
                            assets::IconName::Github,
                            "Source: zano-systems/zview-gui",
                            SOURCE,
                        ))
                        .child(link_row(
                            "about-zview",
                            assets::IconName::Github,
                            "Data acquisition: ZView (wkhadgar/zview)",
                            ZVIEW,
                        )),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(palette().muted))
                        .child("Apache License 2.0."),
                ),
        )
    });
}
