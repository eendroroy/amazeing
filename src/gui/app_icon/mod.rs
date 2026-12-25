//! The app's icon. While the app runs it takes the theme's colours and the shape of the maze's cells, unless the
//! user wants it fixed.

mod colours;
mod place;
mod shapes;

use crate::cli::ColorScheme;
use crate::maze::{UnitShape, UnitShapeKind};
use crate::raster::{fill, rgb};
use colours::Palette;
use eframe::egui;
use image::{RgbImage, Rgba, RgbaImage};
use shapes::Icon;

/// How wide and tall the icon is, in pixels.
const SIDE: u32 = 256;
/// Samples along each axis: the shapes' own units, so points need no scaling.
const SAMPLES: u32 = 1024;
/// How long a change holds before the icon takes it, in seconds, so stepping through themes does not make it flicker.
const HOLD: f64 = 0.3;

/// What the icon shows.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Look {
    shape: UnitShapeKind,
    palette: Palette,
}

impl Look {
    /// The bundled icon.
    pub(super) fn fixed() -> Self {
        Self {
            shape: UnitShapeKind::Hexagon,
            palette: Palette::bundled(),
        }
    }

    /// `scheme`, shown under the name `theme`, on a maze of `shape`.
    pub(super) fn of(theme: &str, scheme: &ColorScheme, shape: UnitShape) -> Self {
        // A shape without an icon looks like a hexagon, so that going from one to the other changes nothing.
        let shape = shape.kind();
        Self {
            shape: icon(shape).map_or(UnitShapeKind::Hexagon, |_| shape),
            palette: Palette::of(theme, scheme),
        }
    }

    /// The icon, `side` pixels wide and tall.
    fn picture(&self, side: u32) -> RgbaImage {
        let icon = icon(self.shape).unwrap_or(&shapes::HEXAGON);
        let (across, each) = (SAMPLES, SAMPLES / side);
        // Beyond the outline the samples have its colour too, so that edges fade out without a fringe.
        let mut colours = RgbImage::from_pixel(across, across, rgb(self.palette.outline));
        let mut inside = RgbImage::new(across, across);
        fill(&mut inside, icon.outline, rgb(0xffffff));
        for (cell, colour) in icon.route.iter().zip(self.palette.route(icon.route.len())) {
            fill(&mut colours, cell, rgb(colour));
        }
        for wall in icon.walls {
            fill(&mut colours, wall, rgb(self.palette.wall));
        }
        RgbaImage::from_fn(side, side, |x, y| {
            let mut sums = [0u32; 4];
            for (down, along) in (0..each).flat_map(|down| (0..each).map(move |along| (down, along))) {
                let at = (x * each + along, y * each + down);
                let [r, g, b] = colours.get_pixel(at.0, at.1).0;
                let cover = inside.get_pixel(at.0, at.1).0[0];
                for (sum, value) in sums.iter_mut().zip([r, g, b, cover]) {
                    *sum += u32::from(value);
                }
            }
            Rgba(sums.map(|sum| (sum / (each * each)) as u8))
        })
    }

    /// The icon as the window takes it.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn data(&self) -> egui::IconData {
        egui::IconData {
            width: SIDE,
            height: SIDE,
            rgba: self.picture(SIDE).into_raw(),
        }
    }

    /// The icon as a PNG file.
    #[cfg(any(target_os = "macos", target_arch = "wasm32", test))]
    fn png(&self) -> Vec<u8> {
        let mut png = std::io::Cursor::new(vec![]);
        self.picture(SIDE)
            .write_to(&mut png, image::ImageFormat::Png)
            .expect("a picture in memory can be written as a PNG");
        png.into_inner()
    }
}

/// The icon of a cell shape, for those that stay clear at 32 pixels.
fn icon(shape: UnitShapeKind) -> Option<&'static Icon> {
    Some(match shape {
        UnitShapeKind::Hexagon => &shapes::HEXAGON,
        UnitShapeKind::Penrose => &shapes::PENROSE,
        UnitShapeKind::FloretPentagonal => &shapes::FLORET_PENTAGONAL,
        UnitShapeKind::Deltoidal => &shapes::DELTOIDAL,
        UnitShapeKind::Trihexagonal => &shapes::TRIHEXAGONAL,
        UnitShapeKind::Square => &shapes::SQUARE,
        UnitShapeKind::Rhombus => &shapes::RHOMBUS,
        UnitShapeKind::Cairo => &shapes::CAIRO,
        UnitShapeKind::Basketweave => &shapes::BASKETWEAVE,
        UnitShapeKind::PrismaticPentagonal => &shapes::PRISMATIC_PENTAGONAL,
        UnitShapeKind::OctagonSquare => &shapes::OCTAGON_SQUARE,
        _ => return None,
    })
}

/// The icon in place, and the one about to take over.
#[derive(Debug, Default)]
pub(super) struct AppIcon {
    /// None until one is set, as in a browser that has just loaded the page.
    shown: Option<Look>,
    /// What is wanted instead, and since when.
    coming: Option<(Look, f64)>,
}

/// What to do about the icon now.
#[derive(Debug, PartialEq)]
enum Next {
    Nothing,
    /// Look again in this many seconds.
    Wait(f64),
    Show(Look),
}

impl AppIcon {
    /// The window opened with `look` as its icon.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn opened_with(look: Look) -> Self {
        Self {
            shown: Some(look),
            coming: None,
        }
    }

    /// Makes `wanted` the icon, once it has been wanted for a moment.
    pub(super) fn follow(&mut self, wanted: Look, ctx: &egui::Context, frame: &eframe::Frame) {
        match self.next(wanted, ctx.input(|input| input.time)) {
            Next::Nothing => {}
            Next::Wait(seconds) => ctx.request_repaint_after(std::time::Duration::from_secs_f64(seconds)),
            Next::Show(look) => place::show(&look, ctx, frame),
        }
    }

    fn next(&mut self, wanted: Look, now: f64) -> Next {
        if self.shown.as_ref() == Some(&wanted) {
            self.coming = None;
            return Next::Nothing;
        }
        let since = match &self.coming {
            Some((look, since)) if *look == wanted => *since,
            _ => now,
        };
        let left = since + HOLD - now;
        if self.shown.is_some() && left > 0.0 {
            self.coming = Some((wanted, since));
            return Next::Wait(left);
        }
        self.coming = None;
        self.shown = Some(wanted.clone());
        Next::Show(wanted)
    }
}

/// Whether the icon can change while the app runs. Wayland takes it from the installed desktop entry alone; the
/// window is a Wayland one wherever these are set.
pub(super) fn can_change() -> bool {
    !cfg!(target_os = "linux")
        || !["WAYLAND_DISPLAY", "WAYLAND_SOCKET"]
            .iter()
            .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
}

#[cfg(test)]
mod tests;
