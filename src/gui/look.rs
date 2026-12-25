//! How the window looks: panels, fields and menus tinted from the maze background, soft rounded widgets
//! with faint outlines, floating menus on shadows, and the chosen and main buttons raised and filled with
//! the accent: the colour halfway between the maze theme's start and goal colours.

use super::canvas::color;
use super::reasons::DisabledReason;
use crate::cli::ColorScheme;
use crate::cli::{contrast, from_oklab, oklab};
use eframe::egui::{self, Color32, CornerRadius, Response, Shape, Stroke, Ui, Vec2, epaint, vec2};

/// How round ordinary widgets are, in points.
const ROUNDING: u8 = 8;
/// How round raised buttons are: the tools and each tab's main button.
pub(super) const BAR_ROUNDING: u8 = 11;
/// How round menus, pop-ups and windows are.
const POPUP_ROUNDING: u8 = 12;

/// The colour that marks a chosen widget: the hue halfway between the start and goal colours, held to a
/// moderate chroma and made light (or, in a light theme, dark) enough to stand 3:1 against the bars, the panel and
/// the buttons, as WCAG asks of the parts of a control.
pub(super) fn accent(scheme: &ColorScheme) -> Color32 {
    look_of(scheme).1
}

/// Most chroma the accent may have: bright enough to find, not vibrating.
const ACCENT_CHROMA: f64 = 0.17;
/// Most chroma the window's own colours take from the background: tinted, not coloured.
const TINT_CHROMA: f64 = 0.02;

/// The palette and accent of `scheme`, worked out once per theme: both search for lightnesses.
fn look_of(scheme: &ColorScheme) -> (Palette, Color32) {
    type Look = ((u32, u32, u32, bool), Palette, Color32);
    static LAST: std::sync::Mutex<Option<Look>> = std::sync::Mutex::new(None);
    let key = (scheme.color_bg, scheme.color_source, scheme.color_destination, scheme.is_light());
    let mut last = LAST.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((cached, palette, accent)) = *last
        && cached == key
    {
        return (palette, accent);
    }
    let palette = Palette::of(scheme);
    let accent = accent_of(scheme, &palette);
    *last = Some((key, palette, accent));
    (palette, accent)
}

fn accent_of(scheme: &ColorScheme, palette: &Palette) -> Color32 {
    let middle = color(scheme.color_source).lerp_to_gamma(color(scheme.color_destination), 0.5);
    let [lightness, a, b] = oklab(packed(middle));
    let chroma = a.hypot(b);
    let keep = if chroma > ACCENT_CHROMA { ACCENT_CHROMA / chroma } else { 1.0 };
    let (a, b) = (a * keep, b * keep);
    let backs = [palette.bar, palette.panel, palette.surface].map(packed);
    let stands_out = |l: f64| backs.iter().all(|&back| contrast(from_oklab([l, a, b]), back) >= 3.0);
    let light = scheme.is_light();
    // Away from the panel: lighter in a dark theme, darker in a light one, only as far as needed.
    let (mut near, mut far) = (lightness, if light { 0.0 } else { 1.0 });
    if !stands_out(near) {
        for _ in 0..30 {
            let mid = (near + far) / 2.0;
            if stands_out(mid) { far = mid } else { near = mid }
        }
        return color(from_oklab([far, a, b]));
    }
    color(from_oklab([lightness, a, b]))
}

/// Black or white, whichever stands further from `accent`: at least 4.5:1 whatever the accent.
fn ink(accent: Color32) -> Color32 {
    let back = packed(accent);
    if contrast(0x000000, back) >= contrast(0xffffff, back) {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

/// A colour as `0xRRGGBB`, as themes and the colour maths keep it; `canvas::color` turns it back.
pub(in crate::gui) fn packed(c: Color32) -> u32 {
    u32::from_be_bytes([0, c.r(), c.g(), c.b()])
}

/// The window's own colours, all drawn from the maze background so the panels feel of a piece with it:
/// a few steps of surface from sunk to raised, two of outline and two of text.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Palette {
    /// Behind the bars: the canvas's own background, so that they take no part of the window from it.
    bar: Color32,
    /// Behind the panels, the one surface raised from it.
    panel: Color32,
    /// Text fields and other places to type into, sunk below the panel.
    sunken: Color32,
    /// Buttons, pickers and other resting widgets.
    surface: Color32,
    /// A widget under the pointer.
    hover: Color32,
    /// A widget being pressed.
    pressed: Color32,
    /// Menus, pop-ups and windows, floating above the panels.
    elevated: Color32,
    /// Faint outlines: panel edges, separators, resting fields.
    border: Color32,
    /// Outlines that should be seen: hovered widgets, windows.
    border_strong: Color32,
    text: Color32,
    /// Hints and other quiet text.
    muted: Color32,
}

impl Palette {
    /// Each colour is found from the contrast it must keep with the panel (or, for hover and pressed, with
    /// a resting button), searched in OKLab lightness at the background's hue. A fixed blend toward white
    /// would not do: near black the same blend barely changes the contrast, and the darkest themes lost
    /// their buttons and outlines.
    fn of(scheme: &ColorScheme) -> Self {
        let [lightness, a, b] = oklab(scheme.color_bg);
        let chroma = a.hypot(b);
        let keep = if chroma > TINT_CHROMA { TINT_CHROMA / chroma } else { 1.0 };
        let (a, b) = (a * keep, b * keep);
        let at = |l: f64| from_oklab([l, a, b]);
        // The nearest lightness, lighter or darker than `from`, that stands `ratio` apart from it.
        let apart = |from: u32, ratio: f64, lighter: bool| {
            let start = oklab(from)[0];
            let (mut near, mut far) = (start, if lighter { 1.0 } else { 0.0 });
            for _ in 0..30 {
                let mid = (near + far) / 2.0;
                if contrast(at(mid), from) >= ratio { far = mid } else { near = mid }
            }
            at(far)
        };
        let light = scheme.is_light();
        let panel = if light {
            at((lightness + 0.02).clamp(0.84, 0.88))
        } else {
            at((lightness + 0.03).clamp(0.19, 0.25))
        };
        let surface = apart(panel, 1.3, true);
        let away = !light;
        Self {
            bar: color(scheme.color_bg),
            panel: color(panel),
            sunken: color(apart(panel, 1.1, light)),
            surface: color(surface),
            hover: color(apart(surface, 1.1, away)),
            pressed: color(apart(surface, 1.2, away)),
            elevated: color(apart(panel, 1.15, true)),
            border: color(apart(panel, 1.8, away)),
            border_strong: color(apart(panel, 3.0, away)),
            text: color(at(if light { 0.22 } else { 0.88 })),
            muted: color(at(if light { 0.42 } else { 0.66 })),
        }
    }
}

/// How tightly widgets are packed. A wide window is used with a mouse and gets the compact one; a narrow
/// one is used by touch and keeps room for fingers.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Density {
    item_spacing: Vec2,
    button_padding: Vec2,
    /// How tall buttons, fields and rows are.
    interact_height: f32,
    /// How wide a checkbox is, its tick, and the arrow that opens a section.
    boxes: (f32, f32, f32),
    window_margin: i8,
}

impl Density {
    /// For fingers: a row and the gap under it are 44 tall.
    const TOUCH: Self = Self {
        item_spacing: vec2(8.0, 8.0),
        button_padding: vec2(10.0, 5.0),
        interact_height: 36.0,
        boxes: (24.0, 14.0, 24.0),
        window_margin: 12,
    };
    /// For a mouse.
    const COMPACT: Self = Self {
        item_spacing: vec2(6.0, 4.0),
        button_padding: vec2(8.0, 3.0),
        interact_height: 24.0,
        boxes: (14.0, 8.0, 18.0),
        window_margin: 8,
    };

    fn of(touch: bool) -> Self {
        if touch { Self::TOUCH } else { Self::COMPACT }
    }

    fn is_on(self, style: &egui::Style) -> bool {
        style.spacing.item_spacing == self.item_spacing && style.spacing.button_padding == self.button_padding
    }
}

/// The ring around the widget keyboard focus is on: the accent, or the text colour where the accent
/// would fall under 3:1 against the bars, the panels or the pop-ups.
pub(super) fn focus_ring(scheme: &ColorScheme) -> Color32 {
    let (palette, accent) = look_of(scheme);
    if ring_seen(accent, &palette) { accent } else { palette.text }
}

/// The least contrast the focus ring keeps against the bars, the panels and the pop-ups.
#[cfg(test)]
pub(super) fn ring_contrast(scheme: &ColorScheme) -> f32 {
    let (palette, _) = look_of(scheme);
    let ring = packed(focus_ring(scheme));
    [palette.bar, palette.panel, palette.elevated]
        .iter()
        .map(|&behind| contrast(ring, packed(behind)))
        .fold(f32::MAX, |least, each| least.min(each as f32))
}

fn ring_seen(colour: Color32, palette: &Palette) -> bool {
    [palette.bar, palette.panel, palette.elevated]
        .iter()
        .all(|&behind| contrast(packed(colour), packed(behind)) >= 3.0)
}

/// How thick the focus ring is and how far outside its widget, in points.
const FOCUS_RING: (f32, f32) = (2.0, 2.0);

/// Rings the widget that has keyboard focus, over everything, when the keyboard moved it there.
pub(super) fn ring_focus(ctx: &egui::Context, scheme: &ColorScheme, by_keyboard: bool) {
    let Some(focused) = ctx.memory(|memory| memory.focused()).filter(|_| by_keyboard) else {
        return;
    };
    let Some(response) = ctx.read_response(focused) else { return };
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("focus ring")));
    let (width, gap) = FOCUS_RING;
    painter.rect_stroke(
        response.rect.expand(gap),
        CornerRadius::same(4),
        Stroke::new(width, focus_ring(scheme)),
        egui::StrokeKind::Outside,
    );
}

/// How long the settings take to slide in or out and a group to open, in seconds. With reduced motion they are there at
/// once.
const SLIDE: f32 = 0.15;

/// How far something that opens is, from 0 to 1 or `to`, on its way there. `to` is reached at once with reduced motion
/// or if it is `held`.
pub(super) fn slid(ctx: &egui::Context, id: egui::Id, to: f32, held: bool) -> f32 {
    let time = if held { 0.0 } else { ctx.global_style().animation_time };
    let now = ctx.animate_value_with_time(id, to, time);
    if time == 0.0 { to } else { now }
}

/// Styles every widget after `scheme`, sized for fingers or for a mouse, unless that is already done.
pub(super) fn dress(ctx: &egui::Context, scheme: &ColorScheme, touch: bool) {
    let (palette, accent) = look_of(scheme);
    let density = Density::of(touch);
    let style = ctx.global_style();
    if style.visuals.selection.bg_fill == accent && style.visuals.panel_fill == palette.panel && density.is_on(&style) {
        return;
    }
    // The hover outline is the accent at 70%, or at full strength where 70% would fade under 3:1.
    let faded = palette.panel.lerp_to_gamma(accent, 0.7);
    let hover_outline = if contrast(packed(faded), packed(palette.panel)) >= 3.0 {
        accent.gamma_multiply(0.7)
    } else {
        accent
    };
    ctx.all_styles_mut(|style| {
        dress_text(&mut style.text_styles);
        let spacing = &mut style.spacing;
        spacing.item_spacing = density.item_spacing;
        spacing.button_padding = density.button_padding;
        spacing.interact_size.y = density.interact_height;
        (spacing.icon_width, spacing.icon_width_inner, spacing.indent) = density.boxes;
        spacing.menu_margin = egui::Margin::same(6);
        spacing.window_margin = egui::Margin::same(density.window_margin);
        spacing.slider_rail_height = 6.0;
        spacing.scroll = egui::style::ScrollStyle::thin();
        style.animation_time = if super::reduced_motion() { 0.0 } else { SLIDE };
        // Digits of one width, so that values line up and do not shake as they change.
        style.drag_value_text_style = egui::TextStyle::Monospace;

        dress_visuals(&mut style.visuals, &palette, accent);
        dress_widgets(&mut style.visuals.widgets, &palette, accent, hover_outline);
    });
}

/// The size and family of every kind of text.
fn dress_text(styles: &mut std::collections::BTreeMap<egui::TextStyle, egui::FontId>) {
    use egui::{FontFamily, FontId, TextStyle};
    for (text, size) in [
        (TextStyle::Small, 11.0),
        (TextStyle::Body, 13.5),
        (TextStyle::Button, 13.5),
        (TextStyle::Monospace, 12.5),
        (TextStyle::Heading, 18.0),
    ] {
        let family = if text == TextStyle::Monospace {
            FontFamily::Monospace
        } else {
            FontFamily::Proportional
        };
        styles.insert(text, FontId::new(size, family));
    }
}

/// Panels, windows, selections and shadows after the palette.
fn dress_visuals(visuals: &mut egui::Visuals, palette: &Palette, accent: Color32) {
    visuals.selection.bg_fill = accent;
    visuals.selection.stroke = Stroke::new(1.0, ink(accent));
    visuals.hyperlink_color = accent;
    visuals.text_cursor.stroke = Stroke::new(2.0, accent);
    visuals.panel_fill = palette.panel;
    visuals.window_fill = palette.elevated;
    visuals.window_stroke = Stroke::new(1.0, palette.border_strong);
    visuals.extreme_bg_color = palette.sunken;
    visuals.text_edit_bg_color = Some(palette.sunken);
    visuals.faint_bg_color = palette.surface.gamma_multiply(0.5);
    visuals.code.bg_color = palette.surface;
    visuals.window_corner_radius = CornerRadius::same(POPUP_ROUNDING);
    visuals.menu_corner_radius = CornerRadius::same(POPUP_ROUNDING);
    let shade = Color32::from_black_alpha(if visuals.dark_mode { 140 } else { 40 });
    visuals.window_shadow = epaint::Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: shade,
    };
    visuals.popup_shadow = epaint::Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: shade,
    };
    visuals.slider_trailing_fill = true;
    visuals.handle_shape = egui::style::HandleShape::Circle;
    visuals.collapsing_header_frame = false;
    visuals.indent_has_left_vline = false;
    // Hints and small names take the muted colour, which keeps 3:1 on the panel in light themes too.
    visuals.weak_text_color = Some(palette.muted);
}

/// Every state of a widget after the palette.
fn dress_widgets(widgets: &mut egui::style::Widgets, palette: &Palette, accent: Color32, hover_outline: Color32) {
    widgets.noninteractive.bg_fill = palette.panel;
    widgets.noninteractive.weak_bg_fill = palette.panel;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.border);
    // Labels sit between the text of widgets and the hints.
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.text.lerp_to_gamma(palette.muted, 0.4));
    for (state, fill, stroke) in [
        (&mut widgets.inactive, palette.surface, Stroke::new(1.0, palette.border)),
        (&mut widgets.hovered, palette.hover, Stroke::new(1.0, hover_outline)),
        (&mut widgets.active, palette.pressed, Stroke::new(1.5, accent)),
        (&mut widgets.open, palette.hover, Stroke::new(1.0, palette.border_strong)),
    ] {
        // Buttons take the weak fill; check boxes, radio buttons and slider handles the stronger one, so
        // that they still show on a menu.
        state.weak_bg_fill = fill;
        state.bg_fill = fill.lerp_to_gamma(palette.text, 0.16);
        state.bg_stroke = stroke;
        state.fg_stroke = Stroke::new(1.0, palette.text);
    }
    widgets.hovered.expansion = 1.0;
    widgets.active.expansion = 0.5;
    for state in [
        &mut widgets.noninteractive,
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        state.corner_radius = CornerRadius::same(ROUNDING);
    }
}

/// The fill of the chosen tab, tool or toggle: the accent, faint enough that the one button filled with it stands out.
pub(super) fn tint(visuals: &egui::Visuals) -> Color32 {
    visuals.panel_fill.lerp_to_gamma(visuals.selection.bg_fill, TINT)
}

/// How much of the accent a chosen tab or tool takes.
const TINT: f32 = 0.25;

/// `button` as the chosen one of several: the tint, in a line of the accent. Its name takes [`chosen_name`].
pub(super) fn chosen<'a>(ui: &Ui, button: egui::Button<'a>) -> egui::Button<'a> {
    let visuals = ui.visuals();
    button
        .selected(true)
        .fill(tint(visuals))
        .stroke(Stroke::new(1.0, visuals.selection.bg_fill))
}

/// The name on a chosen button. It would otherwise take the ink of a full accent.
pub(super) fn chosen_name(ui: &Ui, name: impl Into<egui::RichText>) -> egui::RichText {
    name.into().color(ui.visuals().widgets.inactive.fg_stroke.color)
}

/// What a button is among those around it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Rank {
    Plain,
    /// The open tab, the tool in hand, or a page that shows.
    Chosen,
    /// The next thing to do, one to a screen: filled with the accent.
    Main,
}

impl Rank {
    pub(super) fn of(chosen: bool) -> Self {
        if chosen { Self::Chosen } else { Self::Plain }
    }
}

/// A symbol drawn with lines, for a phone's small buttons: the bundled fonts have no such glyphs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Icon {
    Play,
    Pause,
    Back,
    Step,
    Reset,
    /// An arrow down, for a list.
    More,
    /// Three lines, for a menu.
    Menu,
    /// Three dots, for what has no button of its own.
    Dots,
    Eye,
    /// A window with a panel at its left.
    Panel,
    /// Four corners.
    Fit,
    /// Two arrows apart, for Focus, and two that meet, for the way back.
    Focus,
    Unfocus,
    /// Three sliders.
    Settings,
    /// A cross.
    Close,
}

/// How large a button holding only an icon is: 30 × 24 for a mouse, 36 square for fingers, so that a row of them
/// fits a phone.
pub(super) fn icon_button_size(ui: &Ui) -> egui::Vec2 {
    let height = control_height(ui);
    vec2((height * 1.25).min(36.0), height)
}

/// A button showing `icon`, as tall as the row's buttons.
pub(super) fn icon_button(ui: &mut Ui, icon: Icon, enabled: bool) -> Response {
    let size = icon_button_size(ui);
    let response = ui.add_enabled(enabled, egui::Button::new("").min_size(size));
    let colour = ui.style().interact(&response).fg_stroke.color;
    let colour = if enabled { colour } else { ui.visuals().weak_text_color() };
    draw_icon(ui.painter(), response.rect.center(), size.y * 0.32, icon, colour);
    response
}

/// Draws `icon` in a square `2 * r` across around `at`.
pub(super) fn draw_icon(painter: &egui::Painter, at: egui::Pos2, r: f32, icon: Icon, colour: Color32) {
    let stroke = Stroke::new((r * 0.28).max(1.5), colour);
    let p = |x: f32, y: f32| at + vec2(x * r, y * r);
    let triangle = |points: Vec<egui::Pos2>| Shape::convex_polygon(points, colour, Stroke::NONE);
    let bar = |x: f32| Shape::line_segment([p(x, -0.8), p(x, 0.8)], stroke);
    let shapes = match icon {
        Icon::Play => vec![triangle(vec![p(-0.6, -0.85), p(0.8, 0.0), p(-0.6, 0.85)])],
        Icon::Pause => vec![bar(-0.4), bar(0.4)],
        Icon::Back => vec![bar(-0.75), triangle(vec![p(0.75, -0.8), p(0.75, 0.8), p(-0.45, 0.0)])],
        Icon::Step => vec![triangle(vec![p(-0.75, -0.8), p(0.45, 0.0), p(-0.75, 0.8)]), bar(0.75)],
        Icon::Menu => [-0.6, 0.0, 0.6]
            .map(|y| Shape::line_segment([p(-0.85, y), p(0.85, y)], stroke))
            .to_vec(),
        Icon::Dots => [-0.75, 0.0, 0.75]
            .map(|x| Shape::circle_filled(p(x, 0.0), r * 0.2, colour))
            .to_vec(),
        Icon::Eye => {
            let lid = |side: f32| {
                let across = (0..=16).map(|i| i as f32 / 8.0 - 1.0);
                Shape::line(across.map(|x| p(x, side * 0.65 * (1.0 - x * x))).collect(), stroke)
            };
            vec![lid(-1.0), lid(1.0), Shape::circle_filled(at, r * 0.28, colour)]
        }
        Icon::Panel => {
            let frame = egui::Rect::from_min_max(p(-0.85, -0.7), p(0.85, 0.7));
            let side = frame.with_max_x(p(-0.25, 0.0).x);
            vec![
                Shape::rect_filled(side, r * 0.15, colour),
                Shape::rect_stroke(frame, r * 0.15, stroke, egui::StrokeKind::Middle),
            ]
        }
        Icon::Fit => [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, y)| Shape::line(vec![p(x * 0.8, y * 0.3), p(x * 0.8, y * 0.8), p(x * 0.3, y * 0.8)], stroke))
            .to_vec(),
        // Each arrow is a line from near the middle, and a corner at the end it points to.
        Icon::Focus | Icon::Unfocus => [1.0, -1.0]
            .into_iter()
            .flat_map(|side| {
                let (tip, back) = if icon == Icon::Focus { (0.8, 0.2) } else { (0.15, 0.75) };
                let q = |x: f32, y: f32| p(side * x, -side * y);
                let shaft = Shape::line_segment([q(0.15, 0.15), q(0.8, 0.8)], stroke);
                [shaft, Shape::line(vec![q(back, tip), q(tip, tip), q(tip, back)], stroke)]
            })
            .collect(),
        Icon::Settings => [(-0.6, 0.35), (0.0, -0.35), (0.6, 0.15)]
            .into_iter()
            .flat_map(|(y, knob)| {
                let track = Shape::line_segment([p(-0.85, y), p(0.85, y)], stroke);
                [track, Shape::circle_filled(p(knob, y), r * 0.26, colour)]
            })
            .collect(),
        Icon::Close => [-1.0, 1.0]
            .map(|side| Shape::line_segment([p(-0.65 * side, -0.65), p(0.65 * side, 0.65)], stroke))
            .to_vec(),
        Icon::More => vec![triangle(vec![p(-0.7, -0.35), p(0.7, -0.35), p(0.0, 0.45)])],
        Icon::Reset => {
            // Most of a circle, with an arrowhead at its open end.
            let arc: Vec<_> = (0..=20)
                .map(|i| {
                    let a = std::f32::consts::PI * (0.35 + 1.6 * i as f32 / 20.0);
                    p(0.75 * a.cos(), -0.75 * a.sin())
                })
                .collect();
            let end = *arc.last().unwrap_or(&at);
            vec![
                Shape::line(arc, stroke),
                triangle(vec![end + vec2(-0.45, -0.1) * r, end + vec2(0.45, -0.1) * r, end + vec2(0.0, 0.5) * r]),
            ]
        }
    };
    painter.extend(shapes);
}

/// A button of a bar or the settings, its text centred in `size`. A disabled one rests as a plain one does, so it does
/// not pass for a faded choice.
pub(super) fn button(
    ui: &mut Ui,
    text: impl Into<egui::RichText>,
    rank: Rank,
    enabled: bool,
    size: egui::Vec2,
) -> Response {
    let rank = if enabled { rank } else { Rank::Plain };
    let text = match rank {
        Rank::Plain => text.into(),
        Rank::Chosen => chosen_name(ui, text),
        // Strong text would otherwise take the panel's text colour, which fades on the accent.
        Rank::Main => text.into().color(ui.visuals().selection.stroke.color),
    };
    let button = egui::Button::new((egui::Atom::grow(), text, egui::Atom::grow()))
        // The padding alone is the name's margin.
        .gap(0.0)
        .corner_radius(BAR_ROUNDING)
        .min_size(size);
    let button = match rank {
        Rank::Plain => button,
        Rank::Chosen => chosen(ui, button),
        Rank::Main => button.selected(true),
    };
    ui.add_enabled(enabled, button)
}

/// How tall a control is: 24 for a mouse, 36 for fingers. Read from the window's style, since a row may set a height
/// of its own.
pub(super) fn control_height(ui: &Ui) -> f32 {
    ui.ctx().global_style().spacing.interact_size.y
}

/// Whether controls are sized for fingers.
pub(super) fn for_fingers(ui: &Ui) -> bool {
    control_height(ui) == Density::TOUCH.interact_height
}

/// How wide `text` is on a button.
pub(super) fn text_width(ui: &Ui, text: &str) -> f32 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER);
    galley.size().x.ceil()
}

/// How wide `value` is in a number's box.
pub(super) fn value_width(ui: &Ui, value: &str) -> f32 {
    let font = ui.style().drag_value_text_style.resolve(ui.style());
    let galley = ui.painter().layout_no_wrap(value.to_owned(), font, Color32::PLACEHOLDER);
    galley.size().x.ceil() + 2.0 * ui.spacing().button_padding.x
}

/// How wide a row of main buttons with these names, `gap` apart, is where each has its name and margins.
pub(super) fn button_row_width(ui: &Ui, names: &[&str], gap: f32) -> f32 {
    let margins = 2.0 * ui.spacing().button_padding.x;
    let buttons: f32 = names.iter().map(|name| text_width(ui, name) + margins).sum();
    buttons + names.len().saturating_sub(1) as f32 * gap
}

/// The sizes of a row of main buttons with these names, each an equal share of the row. Where a name needs more
/// than its share, each gets its name's width and an equal share of what is left, on narrower margins if need be.
pub(super) fn button_row<const N: usize>(ui: &mut Ui, names: [&str; N], height: f32) -> [egui::Vec2; N] {
    let spacing = ui.spacing();
    let margins = 2.0 * spacing.button_padding.x;
    let room = ui.available_width() - (N - 1) as f32 * spacing.item_spacing.x;
    let share = room / N as f32;
    let widths = names.map(|name| text_width(ui, name));
    if widths.iter().all(|width| width + margins <= share) {
        return [vec2(share, height); N];
    }
    let left = ((room - widths.iter().sum::<f32>()) / N as f32).max(0.0);
    if left < margins {
        ui.spacing_mut().button_padding.x = left / 2.0;
    }
    widths.map(|width| vec2(width + left, height))
}

/// The sunken frame a segmented control's choices sit in.
pub(super) fn segment_frame(scheme: &ColorScheme) -> egui::Frame {
    let palette = Palette::of(scheme);
    egui::Frame::new()
        .fill(palette.sunken)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(BAR_ROUNDING + 3)
        .inner_margin(2)
}

/// A drop-down of `values`, each shown by `title`, the chosen one on its face. `combo` brings the box's
/// id or label and size. Returns the box's response, for its hover text and why it is off, and whether
/// the choice changed.
pub(super) fn drop_down<T: Clone + PartialEq, S: Into<egui::WidgetText>>(
    ui: &mut Ui,
    combo: egui::ComboBox,
    value: &mut T,
    values: &[T],
    title: impl Fn(&T) -> S,
) -> (Response, bool) {
    let before = value.clone();
    let response = combo
        .selected_text(title(value))
        .show_ui(ui, |ui| {
            for option in values {
                ui.selectable_value(value, option.clone(), title(option));
            }
        })
        .response;
    let changed = *value != before;
    (response, changed)
}

/// Side-by-side choices in a sunken track, the chosen one tinted with the accent.
/// Returns the one clicked.
pub(super) fn segmented(ui: &mut Ui, scheme: &ColorScheme, names: &[&str], chosen: usize) -> Option<usize> {
    segmented_or(ui, scheme, names, chosen, &[], SEGMENT_WIDTH)
}

/// As [`segmented`], with the choices that have a reason in `refusals` greyed out, saying it, and each at most `most`
/// points wide.
pub(super) fn segmented_or(
    ui: &mut Ui,
    scheme: &ColorScheme,
    names: &[&str],
    chosen: usize,
    refusals: &[Option<&str>],
    most: f32,
) -> Option<usize> {
    let height = control_height(ui);
    let mut clicked = None;
    let sizes = segment_widths(ui, names, most).map(|width| vec2(width, height));
    segment_frame(scheme).show(ui, |ui| {
        ui.horizontal(|ui| {
            // Buttons no taller than the choices.
            ui.spacing_mut().interact_size.y = height;
            ui.spacing_mut().button_padding.y = ui.spacing().button_padding.y.min((height - 14.0).max(0.0) / 2.0);
            ui.spacing_mut().item_spacing.x = 2.0;
            // The choices are centred in their width, so they need little padding of their own.
            ui.spacing_mut().button_padding.x = SEGMENT_PADDING;
            ui.spacing_mut().icon_spacing = 0.0;
            for ((index, name), size) in names.iter().enumerate().zip(sizes.clone()) {
                let response = if index == chosen {
                    button(ui, *name, Rank::Chosen, true, size)
                } else {
                    let quiet = egui::Button::new((egui::Atom::grow(), *name, egui::Atom::grow()))
                        .frame_when_inactive(false)
                        .corner_radius(BAR_ROUNDING)
                        .min_size(size);
                    let refusal = refusals.get(index).copied().flatten();
                    let quiet = if refusal.is_some() {
                        // A flat grey plate, so an off choice does not pass for one that only rests.
                        let grey = Palette::of(scheme).muted.gamma_multiply(0.35);
                        quiet.frame_when_inactive(true).fill(grey).stroke(Stroke::NONE)
                    } else {
                        quiet
                    };
                    let response = ui.add_enabled(refusal.is_none(), quiet);
                    response.on_disabled_reason(refusal.unwrap_or_default())
                };
                if response.clicked() {
                    clicked = Some(index);
                }
            }
        });
    });
    clicked
}

/// How wide each choice of a segmented control is at most unless it fills its place, in points.
pub(super) const SEGMENT_WIDTH: f32 = 76.0;
/// Room on each side of a choice's name, in points.
const SEGMENT_PADDING: f32 = 2.0;
/// Room beyond the padding that the longest name keeps, in points, before choices stop being equally wide.
const SEGMENT_AIR: f32 = 8.0;

/// How wide each choice of a segmented control is: all as wide, up to `most`, when that fits
/// every name with [`SEGMENT_AIR`] to spare; otherwise each as wide as its name, sharing what room is left, so a long name never
/// pushes the control past the space it has.
fn segment_widths<'a>(ui: &Ui, names: &'a [&str], most: f32) -> impl Iterator<Item = f32> + Clone + use<'a> {
    let count = names.len().max(1) as f32;
    // The frame's margin and stroke, and the gaps between choices.
    let room = ui.available_width() - 6.0 - 2.0 * (count - 1.0);
    let font = egui::TextStyle::Button.resolve(ui.style());
    let needs: Vec<f32> = names
        .iter()
        .map(|name| {
            let text = ui.painter().layout_no_wrap((*name).to_owned(), font.clone(), Color32::WHITE);
            text.size().x + 2.0 * SEGMENT_PADDING
        })
        .collect();
    let even = most.min(room / count);
    let air = if even < most { SEGMENT_AIR } else { 0.0 };
    let fits = needs.iter().all(|need| *need + air <= even);
    let spare = ((room - needs.iter().sum::<f32>()) / count).max(0.0);
    needs.into_iter().map(move |need| if fits { even } else { need + spare })
}
/// How tall a segmented control is with its frame, in points.
pub(super) fn segmented_height(ui: &Ui) -> f32 {
    control_height(ui) + 6.0
}

/// The title of a group of settings: smaller than their names, and strong.
pub(super) fn title(text: &str) -> egui::RichText {
    egui::RichText::new(text).size(TITLE_SIZE).strong()
}

/// How large a group's title is, in points.
const TITLE_SIZE: f32 = 12.0;

/// The room above a group of settings, in points.
pub(super) const GROUP_GAP: f32 = 8.0;

pub(super) fn heading(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.label(title(text))
}

/// The window palette's contrast targets for `scheme`, measured, as `docs/reference/themes.md` lists them.
#[cfg(test)]
pub(super) fn palette_checks(scheme: &ColorScheme) -> Vec<crate::gui::themes::rules::Check> {
    use crate::gui::themes::rules::Check;
    let (p, accent) = look_of(scheme);
    let ratio = |a: Color32, b: Color32| contrast(packed(a), packed(b));
    let mut checks = vec![
        Check::min("sunken/panel", ratio(p.sunken, p.panel), 1.1),
        Check::min("surface/panel", ratio(p.surface, p.panel), 1.3),
        Check::min("hover/surface", ratio(p.hover, p.surface), 1.1),
        Check::min("pressed/surface", ratio(p.pressed, p.surface), 1.2),
        Check::min("elevated/panel", ratio(p.elevated, p.panel), 1.15),
        Check::min("border/panel", ratio(p.border, p.panel), 1.8),
        Check::min("border strong/panel", ratio(p.border_strong, p.panel), 3.0),
        Check::min("muted/panel", ratio(p.muted, p.panel), 4.5),
        Check::min("accent/panel", ratio(accent, p.panel), 3.0),
        Check::min("accent/surface", ratio(accent, p.surface), 3.0),
        Check::min("ink/accent", ratio(ink(accent), accent), 4.5),
        Check::max("accent chroma", crate::cli::chroma(packed(accent)), ACCENT_CHROMA + 0.005),
    ];
    let tint = p.panel.lerp_to_gamma(accent, TINT);
    checks.extend([
        Check::min("border/bar", ratio(p.border, p.bar), 1.7),
        Check::min("muted/bar", ratio(p.muted, p.bar), 4.5),
        Check::min("accent/bar", ratio(accent, p.bar), 3.0),
        Check::min("text/tint", ratio(p.text, tint), 7.0),
    ]);
    for (back, what) in [
        (p.bar, "bar"),
        (p.panel, "panel"),
        (p.sunken, "sunken"),
        (p.surface, "surface"),
        (p.elevated, "elevated"),
    ] {
        checks.push(Check::min(&format!("text/{what}"), ratio(p.text, back), 9.0));
    }
    for (back, what) in [(p.hover, "hover"), (p.pressed, "pressed")] {
        checks.push(Check::min(&format!("text/{what}"), ratio(p.text, back), 7.0));
    }
    let text = oklab(packed(p.text))[0];
    checks.push(if scheme.is_light() {
        Check::min("text lightness", text, 0.20)
    } else {
        Check::max("text lightness", text, 0.90)
    });
    checks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chosen_button_takes_the_theme_colour_with_readable_text() {
        let ctx = egui::Context::default();
        for name in crate::gui::themes::names() {
            let scheme = crate::gui::themes::bundled(name).unwrap();
            dress(&ctx, &scheme, false);
            let style = ctx.global_style();
            assert_eq!(style.visuals.selection.bg_fill, accent(&scheme), "{name}");
            assert_eq!(style.visuals.widgets.inactive.corner_radius, CornerRadius::same(ROUNDING));
            let ink = style.visuals.selection.stroke.color;
            assert!(crate::cli::contrast(packed(ink), packed(accent(&scheme))) >= 3.0, "{name}");
        }
    }

    #[test]
    fn a_mouse_gets_tight_rows_and_fingers_get_room() {
        let ctx = egui::Context::default();
        let scheme = crate::gui::themes::bundled(crate::gui::themes::names().next().unwrap()).unwrap();
        for touch in [false, true, false] {
            dress(&ctx, &scheme, touch);
            let style = ctx.global_style();
            let density = Density::of(touch);
            assert!(density.is_on(&style), "touch {touch}");
            assert_eq!(style.spacing.interact_size.y, density.interact_height);
            assert_eq!(style.spacing.icon_width, density.boxes.0);
        }
        let (mouse, touch) = (Density::of(false), Density::of(true));
        assert!(mouse.item_spacing.y < touch.item_spacing.y);
        assert!(mouse.interact_height >= 24.0);
        assert!(touch.interact_height >= 36.0 && touch.interact_height + touch.item_spacing.y >= 44.0);
        // Boxes and arrows are the smallest things to tap.
        assert!(touch.boxes.0.min(touch.boxes.2) >= 24.0);
    }

    #[test]
    fn panel_text_is_readable_and_widgets_stand_out_in_every_theme() {
        for (name, scheme) in crate::gui::themes::rules::every_scheme_file() {
            for check in palette_checks(&scheme) {
                assert!(check.pass, "{name}: {check}");
            }
        }
    }
}
