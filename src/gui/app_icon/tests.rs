use super::*;
use crate::geometry::Point;
use crate::gui::hit_grid::distance_to;
use crate::gui::themes;
use crate::util::edges;
use std::fmt::Write;
use std::path::{Path, PathBuf};

/// The shapes with an icon of their own, with the name of their picture.
const DRAWN: [(UnitShapeKind, &str); 11] = [
    (UnitShapeKind::Hexagon, "hexagon"),
    (UnitShapeKind::Penrose, "penrose"),
    (UnitShapeKind::FloretPentagonal, "floret-pentagonal"),
    (UnitShapeKind::Deltoidal, "deltoidal"),
    (UnitShapeKind::Trihexagonal, "trihexagonal"),
    (UnitShapeKind::Square, "square"),
    (UnitShapeKind::Rhombus, "rhombus"),
    (UnitShapeKind::Cairo, "cairo"),
    (UnitShapeKind::Basketweave, "basketweave"),
    (UnitShapeKind::PrismaticPentagonal, "prismatic-pentagonal"),
    (UnitShapeKind::OctagonSquare, "octagon-square"),
];

fn look(theme: &str, shape: UnitShapeKind) -> Look {
    Look::of(theme, &themes::bundled(theme).unwrap(), shape.as_shape())
}

fn picture_path(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("contrib/image").join(file)
}

/// The polygons of a picture in `contrib/image`, each with its colour; none without the picture.
fn polygons(file: &str) -> Vec<(Vec<Point>, u32)> {
    let text = std::fs::read_to_string(picture_path(file)).unwrap_or_default();
    text.lines()
        .filter_map(|line| line.strip_prefix("<polygon points=\""))
        .map(|line| {
            let (points, rest) = line.split_once("\" fill=\"#").unwrap();
            let points = points.split(' ').map(|point| {
                let (x, y) = point.split_once(',').unwrap();
                (x.parse().unwrap(), y.parse().unwrap())
            });
            (points.collect(), u32::from_str_radix(&rest[..6], 16).unwrap())
        })
        .collect()
}

/// The cells of `look`, the route's first, each with its colour.
fn cells(look: &Look) -> Vec<(Vec<Point>, u32)> {
    let icon = icon(look.shape).unwrap();
    let route = icon.route.iter().zip(look.palette.route(icon.route.len()));
    let walls = icon.walls.iter().map(|wall| (wall, look.palette.wall));
    route.chain(walls).map(|(cell, colour)| (cell.to_vec(), colour)).collect()
}

/// Whether the picture has the cells of `look`, in any order, on an outline of its colour.
fn is_like(look: &Look, file: &str) -> bool {
    let (outline, drawn): (Vec<_>, Vec<_>) = polygons(file)
        .into_iter()
        .partition(|(_, colour)| *colour == look.palette.outline);
    let cells = cells(look);
    !outline.is_empty() && cells.len() == drawn.len() && cells.iter().all(|cell| drawn.contains(cell))
}

fn write_picture(look: &Look, file: &str) {
    let outline = (icon(look.shape).unwrap().outline.to_vec(), look.palette.outline);
    let mut svg = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1024\" height=\"1024\" viewBox=\"0 0 1024 1024\">\n",
    );
    for (points, colour) in std::iter::once(outline).chain(cells(look)) {
        let points: Vec<String> = points.iter().map(|(x, y)| format!("{x:.2},{y:.2}")).collect();
        writeln!(svg, "<polygon points=\"{}\" fill=\"#{colour:06x}\"/>", points.join(" ")).unwrap();
    }
    svg.push_str("</svg>\n");
    let path = picture_path(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, svg).unwrap();
}

/// Draw the pictures that are missing or out of date with
/// `UPDATE_ICONS=1 cargo test --lib icon_pictures_are_up_to_date`.
#[test]
fn icon_pictures_are_up_to_date() {
    let update = std::env::var_os("UPDATE_ICONS").is_some();
    for (theme, _) in themes::all() {
        for (shape, name) in DRAWN {
            let (look, file) = (look(theme, shape), format!("icons/{theme}/{name}.svg"));
            if update && !is_like(&look, &file) {
                write_picture(&look, &file);
            }
            assert!(
                is_like(&look, &file),
                "{file} is out of date; run `UPDATE_ICONS=1 cargo test --lib icon_pictures_are_up_to_date`"
            );
        }
    }
    assert!(is_like(&Look::fixed(), "icon.svg"), "the bundled icon is not the fixed one");
}

/// The icons a phone or a desktop shows for the installed browser app, by their files in `web`. The maskable one is
/// opaque, as large as fits the circle some phones cut it to, and serves iPhones too.
fn web_icons() -> [(&'static str, RgbaImage); 3] {
    use image::imageops::{FilterType, overlay, resize};
    let large = Look::fixed().picture(512);
    let small = |side| resize(&large, side, side, FilterType::Triangle);
    let mut maskable = RgbaImage::from_pixel(512, 512, Rgba([0x07, 0x0a, 0x0d, 0xff]));
    overlay(&mut maskable, &small(448), 32, 32);
    [("icon-192.png", small(192)), ("icon-maskable.png", maskable), ("icon-512.png", large)]
}

/// Draw them again with `UPDATE_ICONS=1 cargo test --lib web_icons_are_up_to_date`.
#[test]
fn web_icons_are_up_to_date() {
    for (file, icon) in web_icons() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("web").join(file);
        if std::env::var_os("UPDATE_ICONS").is_some() {
            icon.save(&path).unwrap();
        }
        let saved = image::open(&path).unwrap_or_default().into_rgba8();
        let near = |(one, other): (&u8, &u8)| one.abs_diff(*other) <= 2;
        assert!(
            saved.dimensions() == icon.dimensions() && saved.iter().zip(icon.iter()).all(near),
            "{file} is out of date; run `UPDATE_ICONS=1 cargo test --lib web_icons_are_up_to_date`"
        );
    }
}

#[test]
fn routes_go_from_cell_to_neighbour_inside_the_outline() {
    // How near the middle of a side of `a` comes to `b`: far for cells that meet at a corner alone.
    let reach = |a: &[Point], b: &[Point]| {
        edges(a)
            .map(|(from, to)| distance_to(b, (f32::midpoint(from.0, to.0), f32::midpoint(from.1, to.1))))
            .fold(f32::MAX, f32::min)
    };
    for (shape, name) in DRAWN {
        let icon = icon(shape).unwrap();
        assert!(icon.route.len() > 3 && !icon.walls.is_empty(), "{name}");
        for pair in icon.route.windows(2) {
            let gap = reach(pair[0], pair[1]).min(reach(pair[1], pair[0]));
            assert!(gap < 45.0, "{name}: {gap}");
        }
        let points = icon.route.iter().chain(icon.walls).flat_map(|cell| cell.iter());
        for &(x, y) in points.chain(icon.outline) {
            assert!((90.0..=934.0).contains(&x) && (90.0..=934.0).contains(&y), "{name}: {x}, {y}");
        }
    }
}

#[test]
fn a_shape_without_an_icon_takes_the_hexagon() {
    let hexagon = look("fjord", UnitShapeKind::Hexagon);
    for shape in UnitShapeKind::ALL {
        let own = DRAWN.iter().any(|(drawn, _)| *drawn == shape);
        assert_eq!(icon(shape).is_some(), own, "{shape:?}");
        assert_eq!(look("fjord", shape) == hexagon, !own || shape == UnitShapeKind::Hexagon, "{shape:?}");
    }
}

#[test]
fn a_picture_is_solid_inside_and_clear_outside() {
    for (shape, name) in DRAWN {
        let look = look("twilight-aurora", shape);
        let picture = look.picture(SIDE);
        assert_eq!(picture.dimensions(), (SIDE, SIDE));
        for (x, y) in [(0, 0), (SIDE - 1, 0), (0, SIDE - 1), (SIDE - 1, SIDE - 1)] {
            assert_eq!(picture.get_pixel(x, y).0[3], 0, "{name}");
        }
        assert_eq!(picture.get_pixel(SIDE / 2, SIDE / 2).0[3], 255, "{name}");
        assert!(picture.pixels().any(|pixel| (1..255).contains(&pixel.0[3])), "{name}: edges are not smooth");
        assert_eq!(picture, look.picture(SIDE));
        assert_eq!(image::load_from_memory(&look.png()).unwrap().to_rgba8(), picture);
    }
}

#[test]
fn a_change_shows_once_it_has_held() {
    let [first, second, third] = ["fjord", "ember-night", "paper-day"].map(|theme| look(theme, UnitShapeKind::Square));
    let waits = |next: Next, seconds: f64| matches!(next, Next::Wait(left) if (left - seconds).abs() < 1e-6);
    // Nothing shown yet, so nothing to keep from flickering.
    let mut icon = AppIcon::default();
    assert_eq!(icon.next(first.clone(), 5.0), Next::Show(first.clone()));
    assert_eq!(icon.next(first.clone(), 5.1), Next::Nothing);

    let mut icon = AppIcon::opened_with(first.clone());
    assert_eq!(icon.next(first.clone(), 0.0), Next::Nothing);
    assert!(waits(icon.next(second.clone(), 10.0), HOLD));
    assert!(waits(icon.next(second, 10.2), HOLD - 0.2));
    // Another theme before the first was shown starts the wait again.
    assert!(waits(icon.next(third.clone(), 10.25), HOLD));
    assert!(matches!(icon.next(third.clone(), 10.5), Next::Wait(_)));
    assert_eq!(icon.next(third.clone(), 10.6), Next::Show(third.clone()));
    assert_eq!(icon.next(third.clone(), 10.7), Next::Nothing);
    // Going back before a change shows leaves the icon alone.
    assert!(waits(icon.next(first.clone(), 11.0), HOLD));
    assert_eq!(icon.next(third, 11.1), Next::Nothing);
    assert!(waits(icon.next(first, 11.4), HOLD));
}
