//! A small PDF writer: pages of filled shapes, lines and text in the standard Helvetica font,
//! enough for printable maze sheets.

use std::fmt::Write;

/// A point on a page, in points (1/72 inch) from its top left corner.
pub(super) type At = (f32, f32);

/// One page's drawing, top-down: what `Page` is told is turned up the PDF's way.
pub(super) struct Page {
    height: f32,
    ops: String,
}

impl Page {
    fn y(&self, y: f32) -> f32 {
        self.height - y
    }

    fn rgb(color: u32) -> (f32, f32, f32) {
        let channel = |shift: u32| ((color >> shift) & 0xff) as f32 / 255.0;
        (channel(16), channel(8), channel(0))
    }

    /// Lines from point to point, each run of `points` a separate stroke, `width` thick.
    pub(super) fn stroke(&mut self, runs: &[Vec<At>], width: f32, color: u32) {
        let (r, g, b) = Self::rgb(color);
        let _ = writeln!(self.ops, "{r:.3} {g:.3} {b:.3} RG {width:.2} w 1 J 1 j");
        for run in runs.iter().filter(|run| run.len() > 1) {
            for (i, &(x, y)) in run.iter().enumerate() {
                let op = if i == 0 { "m" } else { "l" };
                let _ = write!(self.ops, "{x:.2} {:.2} {op} ", self.y(y));
            }
            self.ops.push_str("S\n");
        }
    }

    /// A filled polygon.
    pub(super) fn fill(&mut self, corners: &[At], color: u32) {
        if corners.len() < 3 {
            return;
        }
        let (r, g, b) = Self::rgb(color);
        let _ = write!(self.ops, "{r:.3} {g:.3} {b:.3} rg ");
        for (i, &(x, y)) in corners.iter().enumerate() {
            let op = if i == 0 { "m" } else { "l" };
            let _ = write!(self.ops, "{x:.2} {:.2} {op} ", self.y(y));
        }
        self.ops.push_str("h f\n");
    }

    /// A filled square, `size` wide, from its top left corner.
    pub(super) fn square(&mut self, (x, y): At, size: f32, color: u32) {
        let (r, g, b) = Self::rgb(color);
        let _ = writeln!(self.ops, "{r:.3} {g:.3} {b:.3} rg {x:.2} {:.2} {size:.2} {size:.2} re f", self.y(y + size));
    }

    /// A filled circle.
    pub(super) fn dot(&mut self, (x, y): At, radius: f32, color: u32) {
        let corners: Vec<At> = (0..24)
            .map(|i| {
                let angle = i as f32 / 24.0 * std::f32::consts::TAU;
                (x + radius * angle.cos(), y + radius * angle.sin())
            })
            .collect();
        self.fill(&corners, color);
    }

    /// Text whose baseline starts at `at`, `size` points high; only printable ASCII is kept.
    pub(super) fn text(&mut self, (x, y): At, size: f32, text: &str) {
        let mut escaped = String::new();
        for c in text.chars().filter(|c| c.is_ascii_graphic() || *c == ' ') {
            if matches!(c, '(' | ')' | '\\') {
                escaped.push('\\');
            }
            escaped.push(c);
        }
        let _ = writeln!(self.ops, "0 0 0 rg BT /F1 {size:.1} Tf {x:.2} {:.2} Td ({escaped}) Tj ET", self.y(y));
    }
}

/// How wide `text` is in Helvetica at `size` points, about: an average letter is half a point
/// wide per point of size.
pub(super) fn text_width(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * size * 0.52
}

/// A document of pages, all `size` points wide and high.
pub(super) struct Document {
    size: (f32, f32),
    pages: Vec<String>,
}

impl Document {
    pub(super) fn new(size: (f32, f32)) -> Self {
        Self { size, pages: vec![] }
    }

    /// Draws a new page with `draw`.
    pub(super) fn page(&mut self, draw: impl FnOnce(&mut Page)) {
        let mut page = Page {
            height: self.size.1,
            ops: String::new(),
        };
        draw(&mut page);
        self.pages.push(page.ops);
    }

    /// The document as the bytes of a PDF file.
    pub(super) fn bytes(&self) -> Vec<u8> {
        // Objects: 1 catalog, 2 page tree, 3 font, then a page and its content for each page.
        let mut objects = vec![
            "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
            {
                let kids: Vec<String> = (0..self.pages.len()).map(|i| format!("{} 0 R", 4 + 2 * i)).collect();
                format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), self.pages.len())
            },
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_owned(),
        ];
        let (width, height) = self.size;
        for (i, ops) in self.pages.iter().enumerate() {
            objects.push(format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width:.0} {height:.0}] \
                 /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
                5 + 2 * i
            ));
            objects.push(format!("<< /Length {} >>\nstream\n{ops}endstream", ops.len()));
        }
        let mut out = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
        let mut offsets = vec![];
        for (i, object) in objects.iter().enumerate() {
            offsets.push(out.len());
            out.extend_from_slice(format!("{} 0 obj\n{object}\nendobj\n", i + 1).as_bytes());
        }
        let xref = out.len();
        let mut tail = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
        for offset in offsets {
            let _ = write!(tail, "{offset:010} 00000 n \n");
        }
        let _ = write!(tail, "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objects.len() + 1);
        out.extend_from_slice(tail.as_bytes());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cross_reference_table_points_at_each_object() {
        let mut document = Document::new((200.0, 100.0));
        document.page(|page| {
            page.stroke(&[vec![(10.0, 10.0), (50.0, 10.0)]], 1.0, 0);
            page.text((10.0, 90.0), 8.0, "a (b) \\ c");
        });
        document.page(|page| page.dot((50.0, 50.0), 5.0, 0xff0000));
        let bytes = document.bytes();
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.starts_with("%PDF-1.4"));
        assert!(text.contains("/Count 2"));
        assert!(text.contains("(a \\(b\\) \\\\ c) Tj"));
        let at = |offset: usize, prefix: &str| bytes[offset..].starts_with(prefix.as_bytes());
        let start: usize = text.lines().rev().nth(1).unwrap().parse().unwrap();
        assert!(at(start, "xref"));
        // Every entry's offset lands on its object.
        let table = String::from_utf8_lossy(&bytes[start..]);
        let entries: Vec<usize> = table.lines().skip(3).take(7).map(|line| line[..10].parse().unwrap()).collect();
        for (i, offset) in entries.into_iter().enumerate() {
            assert!(at(offset, &format!("{} 0 obj", i + 1)), "object {}", i + 1);
        }
        // Top-down coordinates: a line 10 points from the top sits at 90 in the PDF's own.
        assert!(text.contains("10.00 90.00 m 50.00 90.00 l S"));
    }
}
