//! Semantic color tokens shared by every view.
//!
//! Views reference roles (`surface`, `warn`, `series_cpu`) rather than raw hex
//! values so that a palette can be swapped as a whole. Values are `0xRRGGBB`
//! unless the field name ends in `_rgba`, which uses `0xRRGGBBAA`.

/// A complete set of color roles for one appearance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// Application background, odd table rows and the expanded session footer.
    pub bg: u32,
    /// Cards, header, titlebar, popovers, buttons and lists.
    pub surface: u32,
    /// Slightly raised surface such as highlighted kernel-object cards.
    pub surface_raised: u32,
    /// Sidebar background.
    pub sidebar: u32,
    /// Borders, inputs and separators.
    pub border: u32,
    /// Outline of chart strips, zoom strips and heap maps.
    pub chart_edge: u32,
    /// Primary text.
    pub fg: u32,
    /// Secondary text.
    pub muted: u32,
    /// Disabled icons and controls.
    pub fg_disabled: u32,
    /// Text drawn on top of an accent-colored fill.
    pub on_accent: u32,
    /// Accent for focus rings, primary actions and highlighted values.
    pub accent: u32,
    /// Hover fill for buttons and rows.
    pub hover: u32,
    /// Active, pressed and selected fill.
    pub active: u32,
    /// Table header fill.
    pub table_head: u32,
    /// Selected table row fill.
    pub row_selected: u32,
    /// Even table row fill.
    pub row_even: u32,
    /// Healthy, free or normal state.
    pub ok: u32,
    /// Busy, locked or attention state.
    pub warn: u32,
    /// Contended, blocked, failed or waiting state.
    pub error: u32,
    /// Background of an actionable error panel.
    pub error_bg: u32,
    /// Informational or in-progress state.
    pub info: u32,
    /// CPU usage series.
    pub series_cpu: u32,
    /// Stack usage series.
    pub series_stack: u32,
    /// Heap usage series.
    pub series_heap: u32,
    /// Step-area fill below zero (waiting threads).
    pub step_fill_negative: u32,
    /// Step-area fill above zero (available tokens).
    pub step_fill_positive: u32,
    /// Shade outside the selected zoom window.
    pub zoom_shade_rgba: u32,
    /// Highlighted zoom band inside a chart.
    pub zoom_band_rgba: u32,
    /// Tag fill and border for available capabilities.
    pub tag_available_bg: u32,
    pub tag_available_border: u32,
    /// Tag fill and border for wait-queue entries.
    pub tag_wait_bg: u32,
    pub tag_wait_border: u32,
    /// Tag fill and border for an active work queue.
    pub tag_active_bg: u32,
    pub tag_active_border: u32,
    /// Tag fill and border for a work queue with backlog.
    pub tag_backlog_bg: u32,
    pub tag_backlog_border: u32,
    /// Tag fill for an idle work queue.
    pub tag_idle_bg: u32,
    /// Zano attribution accent (the logo's "ZA" turquoise, or a darker
    /// shade where turquoise text would be unreadable).
    pub zano: u32,
}

/* Brand scale from the official ZView SVGs (hue ~257°): primary violet
 * #693bdd, gradient #673cdd -> #5432b6 -> #402787 -> #2c1c5c (the fold's
 * dark end), turquoise #77f6f5, light #f1f2f2 and near-black #080808.
 * Dark surfaces derive from the deep end, accents from the primary. */

/// Violet-tinted dark appearance derived from the brand scale (hue ~255°).
pub const DARK: Palette = Palette {
    bg: 0x15112a,
    surface: 0x1e1838,
    surface_raised: 0x2a2249,
    sidebar: 0x19142f,
    border: 0x342b58,
    chart_edge: 0x5a4c8c,
    fg: 0xece9f6,
    muted: 0xa79fc4,
    fg_disabled: 0x625a80,
    on_accent: 0x15112a,
    accent: 0xa28bf6,
    hover: 0x2b2350,
    active: 0x3a2e78,
    table_head: 0x231c40,
    row_selected: 0x2e2560,
    row_even: 0x1a1532,
    ok: 0x6ccb9a,
    warn: 0xe2b65e,
    error: 0xf2848f,
    error_bg: 0x45213a,
    info: 0x7fb5f5,
    series_cpu: 0xa28bf6,
    series_stack: 0x77f6f5,
    series_heap: 0xa8d94a,
    step_fill_negative: 0x4e2440,
    step_fill_positive: 0x3d2f72,
    zoom_shade_rgba: 0x0e0b1daa,
    zoom_band_rgba: 0xd1d5db26,
    tag_available_bg: 0x123a36,
    tag_available_border: 0x2f6b60,
    tag_wait_bg: 0x2e2556,
    tag_wait_border: 0x4e3f8a,
    tag_active_bg: 0x3a3238,
    tag_active_border: 0x7a6440,
    tag_backlog_bg: 0x42263f,
    tag_backlog_border: 0x85505e,
    tag_idle_bg: 0x262046,
    zano: 0x76f6f5,
};

/// Light appearance on the brand's light neutral, with the primary violet as
/// accent and darker status shades so text keeps WCAG AA contrast.
pub const LIGHT: Palette = Palette {
    bg: 0xf1f2f2,
    surface: 0xffffff,
    surface_raised: 0xf4f1fd,
    sidebar: 0xf7f7f9,
    border: 0xdcd8e8,
    chart_edge: 0xa99fd0,
    fg: 0x1b1530,
    muted: 0x5a546e,
    fg_disabled: 0xa9a4bb,
    on_accent: 0xffffff,
    accent: 0x693bdd,
    hover: 0xece8f7,
    active: 0xe6defc,
    table_head: 0xf3f1f8,
    row_selected: 0xe6defc,
    row_even: 0xf8f7fb,
    ok: 0x0f6d4b,
    warn: 0x8a5a00,
    error: 0xb8303f,
    error_bg: 0xfbe6ea,
    info: 0x1f5fb0,
    series_cpu: 0x693bdd,
    series_stack: 0x0e9897,
    series_heap: 0x5b8a0c,
    step_fill_negative: 0xf7d6dc,
    step_fill_positive: 0xe3d9fb,
    zoom_shade_rgba: 0x1b153024,
    zoom_band_rgba: 0x693bdd1f,
    tag_available_bg: 0xdff3ea,
    tag_available_border: 0x8fcdb2,
    tag_wait_bg: 0xebe5fb,
    tag_wait_border: 0xb9a8ef,
    tag_active_bg: 0xfaf0dc,
    tag_active_border: 0xdcb871,
    tag_backlog_bg: 0xfbe4e8,
    tag_backlog_border: 0xe39aa6,
    tag_idle_bg: 0xefedf5,
    zano: 0x07696a,
};

/// Which palette the UI renders with. It follows the window's OS (native) or
/// `prefers-color-scheme` (browser) appearance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Appearance {
    #[default]
    Dark,
    Light,
}

impl Appearance {
    /// The palette for this appearance.
    pub fn palette(self) -> &'static Palette {
        match self {
            Self::Dark => &DARK,
            Self::Light => &LIGHT,
        }
    }

    pub fn is_dark(self) -> bool {
        self == Self::Dark
    }
}

impl From<gpui_kit::WindowAppearance> for Appearance {
    fn from(appearance: gpui_kit::WindowAppearance) -> Self {
        match appearance {
            gpui_kit::WindowAppearance::Light | gpui_kit::WindowAppearance::VibrantLight => {
                Self::Light
            }
            gpui_kit::WindowAppearance::Dark | gpui_kit::WindowAppearance::VibrantDark => {
                Self::Dark
            }
        }
    }
}

/* The UI renders on one thread per process (and each test on its own
 * thread), so the active appearance is thread-local rather than threaded
 * through every render helper. */
thread_local! {
    /// The window's OS / browser appearance.
    static SYSTEM: std::cell::Cell<Appearance> = const { std::cell::Cell::new(Appearance::Dark) };
    /// The user's explicit choice from the header toggle, if any.
    static CHOSEN: std::cell::Cell<Option<Appearance>> = const { std::cell::Cell::new(None) };
}

/// The active appearance: the user's choice, otherwise the system's.
pub fn appearance() -> Appearance {
    CHOSEN
        .with(std::cell::Cell::get)
        .unwrap_or_else(|| SYSTEM.with(std::cell::Cell::get))
}

/// Record the window's system appearance. Callers must re-apply the toolkit
/// theme (`apply_theme`) when the active appearance changes.
pub fn set_system_appearance(appearance: Appearance) {
    SYSTEM.with(|system| system.set(appearance));
}

/// Record (or clear) the user's explicit choice, which overrides the system.
pub fn set_chosen_appearance(appearance: Option<Appearance>) {
    CHOSEN.with(|chosen| chosen.set(appearance));
}

impl Appearance {
    /// The other appearance, for the header toggle.
    pub fn toggled(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }

    /// Stable name used by the stored preference.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    /// Parse a stored preference name.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            _ => None,
        }
    }
}

/// The palette every view renders with.
pub fn palette() -> &'static Palette {
    appearance().palette()
}

#[cfg(test)]
mod tests {
    use super::*;

    /** WCAG 2.x relative luminance of an `0xRRGGBB` color. */
    fn luminance(color: u32) -> f64 {
        let channel = |shift: u32| {
            let c = f64::from((color >> shift) & 0xff) / 255.;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
    }

    fn contrast(a: u32, b: u32) -> f64 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn text_roles_meet_wcag_aa_on_every_base_surface() {
        for p in [DARK, LIGHT] {
            for background in [
                p.bg,
                p.sidebar,
                p.surface,
                p.surface_raised,
                p.table_head,
                p.row_selected,
                p.row_even,
                p.hover,
                p.error_bg,
            ] {
                for (role, text) in [
                    ("fg", p.fg),
                    ("muted", p.muted),
                    ("accent", p.accent),
                    ("ok", p.ok),
                    ("warn", p.warn),
                    ("error", p.error),
                    ("info", p.info),
                ] {
                    let ratio = contrast(text, background);
                    assert!(
                        ratio >= 4.5,
                        "{role} {text:06x} on {background:06x} is {ratio:.2}"
                    );
                }
            }
            assert!(contrast(p.on_accent, p.accent) >= 4.5);
            for background in [p.sidebar, p.surface, p.hover] {
                assert!(contrast(p.zano, background) >= 4.5);
            }
        }
    }

    #[test]
    fn chart_series_stand_out_from_the_surface() {
        for p in [DARK, LIGHT] {
            for series in [p.series_cpu, p.series_stack, p.series_heap] {
                assert!(contrast(series, p.surface) >= 3.);
            }
            assert_ne!(p.series_cpu, p.series_stack);
            assert_ne!(p.series_stack, p.series_heap);
        }
    }

    #[test]
    fn browser_loading_screen_matches_both_palettes() {
        let html = include_str!("../web/index.html");
        for (scheme, p) in [("dark", DARK), ("light", LIGHT)] {
            for (name, color) in [("bg", p.bg), ("fg", p.fg), ("surface", p.surface)] {
                let declaration = format!("--{name}: #{color:06x};");
                assert!(html.contains(&declaration), "{scheme} {declaration}");
            }
        }
    }

    #[test]
    fn appearance_selects_the_matching_palette() {
        assert_eq!(appearance(), Appearance::Dark);
        set_system_appearance(Appearance::Light);
        assert_eq!(palette(), &LIGHT);
        // An explicit choice overrides the system until it is cleared.
        set_chosen_appearance(Some(Appearance::Dark));
        assert_eq!(palette(), &DARK);
        set_system_appearance(Appearance::Light);
        assert_eq!(appearance(), Appearance::Dark);
        set_chosen_appearance(None);
        assert_eq!(appearance(), Appearance::Light);
        set_system_appearance(Appearance::Dark);
        assert_eq!(palette(), &DARK);
        for appearance in [Appearance::Dark, Appearance::Light] {
            assert_eq!(Appearance::parse(appearance.as_str()), Some(appearance));
            assert_eq!(appearance.toggled().toggled(), appearance);
            assert_ne!(appearance.toggled(), appearance);
        }
        assert_eq!(Appearance::parse("solarized"), None);
        assert_eq!(
            Appearance::from(gpui_kit::WindowAppearance::VibrantLight),
            Appearance::Light
        );
        assert_eq!(
            Appearance::from(gpui_kit::WindowAppearance::VibrantDark),
            Appearance::Dark
        );
    }
}
