//! How each area's errors read, in the language shown: the areas keep what went wrong as values, and
//! only here do they become words.

use super::presets::{Fault, PresetError};
use super::text;
use crate::file::FileError;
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
into_text!(VideoError, FileError, PresetError);
