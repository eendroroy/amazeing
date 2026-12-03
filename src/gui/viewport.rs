use eframe::egui::{Vec2, vec2};

const MAX_SCALE: f32 = 20.0;
/// How far below the fitted size zooming out may go.
const MIN_FRACTION_OF_FIT: f32 = 0.25;
/// Largest scale used when fitting, so tiny mazes are not blown up to fill the window.
const MAX_FIT_SCALE: f32 = 4.0;

/// Maps maze pixels to positions relative to the canvas: `screen = offset + world * scale`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Viewport {
    pub(super) scale: f32,
    pub(super) offset: Vec2,
}

impl Viewport {
    /// Centres the whole of `world` in `area`.
    pub(super) fn fit(world: Vec2, area: Vec2) -> Self {
        let scale = (area.x / world.x).min(area.y / world.y).clamp(f32::MIN_POSITIVE, MAX_FIT_SCALE);
        Self {
            scale,
            offset: (area - world * scale) * 0.5,
        }
    }

    /// Scales by `factor`, keeping the maze point under `anchor` where it is.
    pub(super) fn zoom_at(&mut self, factor: f32, anchor: Vec2, fitted: f32) {
        let lowest = fitted * MIN_FRACTION_OF_FIT;
        let scale = (self.scale * factor).clamp(lowest, MAX_SCALE.max(lowest));
        self.offset = anchor - (anchor - self.offset) * (scale / self.scale);
        self.scale = scale;
    }

    pub(super) fn to_world(self, position: Vec2) -> (f32, f32) {
        let world = (position - self.offset) / self.scale;
        vec2(world.x, world.y).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_centres_the_maze() {
        let view = Viewport::fit(vec2(200.0, 100.0), vec2(400.0, 400.0));
        assert_eq!(view.scale, 2.0);
        assert_eq!(view.offset, vec2(0.0, 100.0));
        assert_eq!(Viewport::fit(vec2(10.0, 10.0), vec2(400.0, 400.0)).scale, MAX_FIT_SCALE);
    }

    #[test]
    fn zoom_keeps_the_point_under_the_pointer_and_stays_in_range() {
        let mut view = Viewport::fit(vec2(200.0, 100.0), vec2(400.0, 400.0));
        let anchor = vec2(120.0, 150.0);
        let before = view.to_world(anchor);
        view.zoom_at(3.0, anchor, 2.0);
        assert_eq!(view.scale, 6.0);
        let after = view.to_world(anchor);
        assert!((before.0 - after.0).abs() < 1e-3 && (before.1 - after.1).abs() < 1e-3);

        view.zoom_at(1e6, anchor, 2.0);
        assert_eq!(view.scale, MAX_SCALE);
        view.zoom_at(1e-6, anchor, 2.0);
        assert_eq!(view.scale, 2.0 * MIN_FRACTION_OF_FIT);
    }
}
