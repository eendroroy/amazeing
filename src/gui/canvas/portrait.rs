//! The mouse, the snake and its food as SVG, for the pictures of the themes: the shapes the app draws.

use super::snake::Parts;
use super::*;
use std::fmt::Write as _;

/// A place, x before y, in the units of the picture.
type At = (f32, f32);

/// Draws who walks the maze in one theme's colours.
pub(crate) struct Portrait(Canvas);

impl Portrait {
    /// For a picture whose cells are `pitch` units apart, as the app draws them that many pixels apart.
    pub(crate) fn new(scheme: &ColorScheme, pitch: f32) -> Self {
        let mut canvas = Canvas::new(crate::engine::blank_maze(UnitShape::Square, 1, 1, 1.0), scheme);
        canvas.view.scale = pitch / canvas.cell_size;
        canvas.detail = Some(Detail::of(pitch, None));
        Self(canvas)
    }

    /// The mouse on `middle`, looking `toward`.
    pub(crate) fn mouse(&self, middle: At, toward: At) -> String {
        svg(&self.0.scene(Rect::NOTHING).mouse_parts(middle.into(), toward.into()))
    }

    /// The snake along `body`, head first, and its food, each piece with whether the snake can reach it.
    pub(crate) fn snake(&self, body: &[At], food: &[(At, bool)]) -> String {
        let scene = self.0.scene(Rect::NOTHING);
        let mut parts: Parts = vec![];
        for &(at, reached) in food {
            scene.food_piece(at.into(), reached, &mut parts);
        }
        let mut out = svg(&parts);
        let girth = scene.girth(body.len());
        let lines = scene.dress.snake.lines(scene.detail, scene.density);
        for (grow, line) in lines.map(|(grow, line)| (grow, Some(line))).chain([(0.0, None)]) {
            out.push_str(r#"<g stroke-linecap="round">"#);
            // Tail first, so that what is nearer the head lies on top.
            for at in (1..body.len()).rev() {
                let (from, to, middle) = (body[at], body[at - 1], at as f32 - 0.5);
                let paint = line.unwrap_or_else(|| scene.dress.ramp[usize::from(body_level(middle, body.len()))]);
                let _ = write!(
                    out,
                    r#"<path stroke="{}" stroke-width="{:.2}" d="M{:.1} {:.1}L{:.1} {:.1}"/>"#,
                    hex(paint),
                    2.0 * (girth(middle) + grow),
                    from.0,
                    from.1,
                    to.0,
                    to.1,
                );
            }
            out.push_str("</g>");
        }
        if let Some(&front) = body.first() {
            let front = Pos2::from(front);
            let ahead = body.get(1).map(|&neck| front - Pos2::from(neck));
            out += &svg(&scene.head_parts(front, ahead));
        }
        out
    }
}

fn hex(paint: Color32) -> String {
    format!("#{:06x}", crate::gui::look::packed(paint))
}

/// Circles and polygons, which is all a mouse, a head and food are made of.
fn svg(parts: &Parts) -> String {
    let mut out = String::new();
    for (_, shape) in parts {
        match shape {
            Shape::Circle(circle) => {
                let (at, fill) = (circle.center, hex(circle.fill));
                let _ =
                    write!(out, r#"<circle cx="{:.2}" cy="{:.2}" r="{:.2}" fill="{fill}""#, at.x, at.y, circle.radius);
                if circle.stroke.width > 0.0 {
                    let (line, width) = (hex(circle.stroke.color), circle.stroke.width);
                    let _ = write!(out, r#" stroke="{line}" stroke-width="{width:.2}""#);
                }
                out.push_str("/>");
            }
            Shape::Path(path) => {
                let _ = write!(out, r#"<path fill="{}" d=""#, hex(path.fill));
                for (at, point) in path.points.iter().enumerate() {
                    let _ = write!(out, "{}{:.2} {:.2}", if at == 0 { 'M' } else { 'L' }, point.x, point.y);
                }
                out.push_str(r#"Z"/>"#);
            }
            _ => unreachable!("a mouse, a head and food are circles and polygons"),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_portrait_has_the_outline_and_colours_of_the_app() {
        for (name, scheme) in crate::gui::themes::all() {
            let portrait = Portrait::new(scheme, 14.0);
            let mouse = portrait.mouse((7.0, 7.0), (0.0, 1.0));
            let snake = portrait.snake(&[(7.0, 7.0), (21.0, 7.0), (35.0, 7.0)], &[((49.0, 7.0), true)]);
            let shown = |svg: &str, paint: Color32| svg.contains(&hex(paint));
            for paint in [scheme.color_mouse_coat, scheme.color_mouse_accent, scheme.color_mouse_tail] {
                assert!(shown(&mouse, color(paint)), "{name}: {paint:06x}");
            }
            for paint in [scheme.color_snake_head, scheme.color_food] {
                assert!(shown(&snake, color(paint)), "{name}: {paint:06x}");
            }
            let dress = &portrait.0.dress;
            for (svg, rim) in [(&mouse, &dress.mouse), (&snake, &dress.snake), (&snake, &dress.food)] {
                for (_, line) in rim.lines(Detail::Plain, 1.0) {
                    assert!(shown(svg, line), "{name}");
                }
            }
        }
    }
}
