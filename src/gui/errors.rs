//! How each area's errors read, in the language shown: the areas keep what went wrong as values, and
//! only here do they become words.

use super::forms::MAX_SIDE;
use super::maze_code::CodeError;
use super::presets::{Fault, PresetError};
use super::race::{MAX_LANES, MIN_LANES, RaceError};
use super::recorder::RecordError;
use super::storage::SaveError;
use super::text;
use crate::animation::GifError;
use crate::engine::{GridError, PlayError, SymmetryRefusal};
use crate::file::FileError;
use crate::raster::PictureError;
use crate::video::VideoError;
use std::fmt::{Display, Formatter, Result};

impl Display for VideoError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Size { width, height } => f.write_str(&text::video_bad_size(*width, *height)),
            Self::Write(error) => f.write_str(&text::could_not_save_video(error)),
            Self::Empty => f.write_str(text::nothing_recorded()),
            Self::EncoderStopped => f.write_str(text::encoder_stopped()),
            Self::EncoderStart(error) => f.write_str(&text::could_not_start_encoder(error)),
            Self::EncoderFailed(error) => f.write_str(&text::encoder_failed(error)),
        }
    }
}

impl Display for FileError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Read { path, error } => f.write_str(&text::could_not_read(path, error)),
            Self::Invalid { path, error } => f.write_str(&text::invalid_maze_file(path, error)),
            Self::Empty => f.write_str(text::maze_file_empty()),
            Self::UnknownShape(shape) => f.write_str(&text::maze_unknown_shape(shape)),
            Self::Setting(word) => f.write_str(&text::maze_bad_setting(word)),
            Self::Cell { line, token } => f.write_str(&text::maze_bad_cell(*line, token)),
            Self::RowLength { line, expected, found } => f.write_str(&text::maze_row_length(*line, *expected, *found)),
            Self::NoRows => f.write_str(text::maze_no_rows()),
            Self::MapWidth { line, expected, found } => f.write_str(&text::map_width(*line, *expected, *found)),
            Self::MapCut { line } => f.write_str(&text::map_cut(*line)),
            Self::MapGap { line } => f.write_str(&text::map_gap(*line)),
        }
    }
}

impl Display for PresetError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Name => f.write_str(text::preset_name_rule()),
            Self::Save { path, error } => f.write_str(&text::could_not_save(path, error)),
            Self::ReadMask { mask, error } => f.write_str(&text::could_not_read_mask(mask, error)),
            Self::Encode(error) => f.write_str(&text::could_not_encode_preset(error)),
            Self::Read { path, error } => f.write_str(&text::could_not_read(path, error)),
            Self::Invalid { path, fault } => f.write_str(&text::invalid_preset(path, &fault.to_string())),
        }
    }
}

impl Display for Fault {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Format(error) => f.write_str(error),
            Self::UnknownValue(value) => f.write_str(&text::unknown_value(value)),
            Self::MaskNotHex => f.write_str(text::mask_not_hex()),
            Self::UnknownOutline(stored) => f.write_str(&text::unknown_outline(stored)),
            Self::UnknownEffect(name) => f.write_str(&text::unknown_effect(name)),
        }
    }
}

impl Display for GridError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            // Refusals are worded where the rule is kept.
            Self::Wrap(refusal) | Self::Floors(refusal) => f.write_str(refusal),
            Self::MaskRead { path, error } => {
                f.write_str(&text::could_not_read_mask(&path.display().to_string(), error))
            }
            Self::PresetMask(error) => f.write_str(&text::could_not_read_preset_mask(error)),
            Self::MaskEmpty => f.write_str(text::mask_empty()),
            Self::MaskNoCells => f.write_str(text::mask_no_cells()),
            Self::OutlineNoText => f.write_str(text::outline_no_text()),
            Self::OutlineTooLong(most) => f.write_str(&text::outline_too_long(*most)),
            Self::OutlineFont(error) => f.write_str(&text::outline_font(error)),
            Self::OutlineNoLetters => f.write_str(text::outline_no_letters()),
            Self::WrappedOutline => f.write_str(text::wrapped_no_outline()),
            Self::FloorsOutline => f.write_str(text::floors_no_outline()),
        }
    }
}

impl Display for SymmetryRefusal {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::NotPlain => f.write_str(text::symmetry_not_plain()),
            Self::NoMirror => f.write_str(text::symmetry_no_mirror()),
            Self::NoCentre => f.write_str(text::symmetry_no_centre()),
            Self::TooSmall => f.write_str(text::symmetry_too_small()),
            Self::EvenSides => f.write_str(text::symmetry_even_sides()),
            Self::EndOnLine => f.write_str(text::symmetry_end_on_line()),
            Self::Half(reason) => f.write_str(&text::symmetry_half_refused(reason)),
        }
    }
}

impl Display for PlayError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str(match self {
            Self::EndsNotOpen => text::play_ends_not_open(),
            Self::SameEnds => text::play_same_ends(),
            Self::Unreachable => text::play_unreachable(),
        })
    }
}

impl Display for CodeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let most_floors = crate::maze::floors::MOST_FLOORS;
        let said = match self {
            Self::Empty => text::code_empty().to_owned(),
            Self::NotShape(word) => text::code_not_shape(word),
            Self::NeedsSize => text::code_needs_size().to_owned(),
            Self::NotSize(word) => text::code_not_size(word, MAX_SIDE),
            Self::NeedsMethod => text::code_needs_method().to_owned(),
            Self::NotMethod(word) => text::code_not_method(word),
            Self::NotSettingForm(word) => text::code_not_setting_form(word),
            Self::BadWrap(value) => text::code_bad_wrap(value),
            Self::BadFloors(value) => text::code_bad_floors(value, most_floors),
            Self::BadOutline(value) => text::code_bad_outline(value),
            Self::OutlineFlat => text::code_outline_flat().to_owned(),
            Self::CannotCut(refusal) => text::code_cannot_cut(refusal),
            Self::CannotWrap(refusal) => text::code_cannot_wrap(refusal),
            Self::CannotStack(refusal) => text::code_cannot_stack(refusal),
            Self::BadValue { key, value } => text::code_bad_value(value, key),
            Self::WeaveFlat => text::code_weave_flat().to_owned(),
            Self::NotSymmetric(refusal) => text::symmetry_refused(refusal),
            Self::UnknownSetting(key) => text::code_unknown_setting(key),
        };
        f.write_str(&said)
    }
}

impl Display for RaceError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Lanes => f.write_str(&text::race_lanes(MIN_LANES, MAX_LANES)),
            Self::NeedsEnds => f.write_str(text::race_needs_ends()),
        }
    }
}

impl Display for PictureError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str(match self {
            Self::TooLarge => text::picture_too_large(),
            Self::Empty => text::picture_empty(),
        })
    }
}

impl Display for GifError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Picture(error) => error.fmt(f),
            Self::NotRemade => f.write_str(text::gif_not_remade()),
            Self::Stopped => f.write_str(text::gif_stopped()),
            Self::TooWide(length) => f.write_str(&text::gif_too_wide(*length)),
            Self::Write { path, error } => f.write_str(&text::could_not_write(path, error)),
        }
    }
}

impl Display for SaveError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Save { path, error } => f.write_str(&text::could_not_save(path, error)),
            Self::NotMicromouse => f.write_str(text::not_micromouse()),
            Self::List { folder, error } => f.write_str(&text::could_not_list(folder, error)),
            Self::Encode(error) => f.write_str(&text::could_not_encode_settings(error)),
            Self::Image(error) => f.write_str(&text::could_not_save_image(error)),
            Self::Gif(error) => error.fmt(f),
            #[cfg(target_arch = "wasm32")]
            Self::Browser(error) => error.fmt(f),
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl Display for crate::web::WebError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Download(error) => f.write_str(&text::browser_refused_download(error)),
            Self::Keep => f.write_str(text::browser_would_not_keep()),
        }
    }
}

impl Display for RecordError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            Self::Video(error) => error.fmt(f),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Keep(error) => f.write_str(&text::could_not_save_video(error)),
            #[cfg(target_arch = "wasm32")]
            Self::Start(error) => f.write_str(&text::could_not_start_recording(error)),
            #[cfg(target_arch = "wasm32")]
            Self::Browser(error) => error.fmt(f),
        }
    }
}

/// The CLI and the window's message line take errors as text.
macro_rules! into_text {
    ($($kind:ty),*) => {$(
        impl From<$kind> for String {
            fn from(error: $kind) -> Self {
                error.to_string()
            }
        }
    )*};
}
into_text!(VideoError, FileError, PresetError, GridError, PlayError);
