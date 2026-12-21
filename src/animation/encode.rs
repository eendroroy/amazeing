//! Writing frames as a GIF: only the part that changed, grouped into at most so many frames.

use super::*;

/// Writes `count + 1` frames: `draw(i)` for each group and then `draw(count)` held longer.
pub(super) fn encode(path: &Path, count: usize, mut draw: impl FnMut(usize) -> RgbImage) -> Result<(), GifError> {
    let fail = |error: &dyn std::fmt::Display| GifError::Write {
        path: path.to_owned(),
        error: error.to_string(),
    };
    let mut encoded = || {
        let mut bytes = vec![];
        let mut previous: Option<RgbImage> = None;
        let mut first = Some(draw(0));
        let (width, height) = first.as_ref().map_or((0, 0), |image| (image.width(), image.height()));
        let mut encoder = gif::Encoder::new(&mut bytes, side(width)?, side(height)?, &[]).map_err(|e| fail(&e))?;
        encoder.set_repeat(gif::Repeat::Infinite).map_err(|e| fail(&e))?;
        for index in 0..=count {
            let ms = if index == count { LAST_FRAME_MS } else { FRAME_MS };
            let image = first.take().unwrap_or_else(|| draw(index));
            // Each frame after the first holds only the box where it differs from the one before,
            // drawn over it.
            let (left, top, width, height) = previous
                .as_ref()
                .map_or((0, 0, image.width(), image.height()), |before| changed(before, &image));
            let part = image::imageops::crop_imm(&image, left, top, width, height).to_image();
            let mut frame = gif::Frame::from_rgb_speed(side(width)?, side(height)?, part.as_raw(), 10);
            (frame.left, frame.top) = (side(left)?, side(top)?);
            frame.dispose = gif::DisposalMethod::Keep;
            frame.delay = (ms / 10) as u16;
            encoder.write_frame(&frame).map_err(|e| fail(&e))?;
            previous = Some(image);
        }
        drop(encoder);
        write_bytes(path, &bytes).map_err(|e| fail(&e))
    };
    encoded()
}

/// A picture's side as a GIF holds it.
pub(super) fn side(length: u32) -> Result<u16, GifError> {
    u16::try_from(length).map_err(|_| GifError::TooWide(length))
}

/// The box, as left, top, width and height, around every pixel where `after` differs from
/// `before`; a single pixel when none does, as a frame cannot be empty.
pub(super) fn changed(before: &RgbImage, after: &RgbImage) -> (u32, u32, u32, u32) {
    if before.dimensions() != after.dimensions() {
        return (0, 0, after.width(), after.height());
    }
    let width = after.width() as usize * 3;
    let rows = before.as_raw().chunks(width).zip(after.as_raw().chunks(width));
    let (mut top, mut bottom, mut left, mut right) = (u32::MAX, 0, usize::MAX, 0);
    for (row, (a, b)) in rows.enumerate() {
        let Some(first) = a.iter().zip(b).position(|(x, y)| x != y) else {
            continue;
        };
        let last = width - 1 - a.iter().rev().zip(b.iter().rev()).position(|(x, y)| x != y).unwrap();
        (top, bottom) = (top.min(row as u32), row as u32);
        (left, right) = (left.min(first / 3), right.max(last / 3));
    }
    if top == u32::MAX {
        return (0, 0, 1, 1);
    }
    (left as u32, top, (right - left) as u32 + 1, bottom - top + 1)
}

/// The cells of group `index` when `total` steps are spread over `count` groups.
pub(super) fn group(total: usize, count: usize, index: usize) -> std::ops::Range<usize> {
    total * index / count..total * (index + 1) / count
}
