//! Versioning traits and constants
//!
//! A traits is used so that versions can be selected with generics,
//! which should in theory help the compiler to optimize and remove unnecessary code.
//!
//! This also enables the compiler to compute the canvas size at compile time.

use crate::segment::Mode;

const fn length_bits(version: u8, mode: Mode) -> usize {
    match mode {
        Mode::Numeric => {
            if version <= 9 {
                10
            } else if version <= 26 {
                12
            } else {
                14
            }
        }
        Mode::Alphanumeric => {
            if version <= 9 {
                9
            } else if version <= 26 {
                11
            } else {
                13
            }
        }
        Mode::Byte => {
            if version <= 9 {
                8
            } else {
                16
            }
        }
    }
}

/// Each version corresponds to a specific size and data capacity of the QR code.
pub trait Version {
    const VERSION: u8;
    const WIDTH: usize = 17 + 4 * (Self::VERSION as usize);
    type Canvas;
    const NUMERIC_LENGTH_BITS: usize = length_bits(Self::VERSION, Mode::Numeric);
    const ALPHANUMERIC_LENGTH_BITS: usize = length_bits(Self::VERSION, Mode::Alphanumeric);
    const BYTE_LENGTH_BITS: usize = length_bits(Self::VERSION, Mode::Byte);
}

// TODO: Use a macro to generate these structs and impls
pub struct V1;
impl Version for V1 {
    const VERSION: u8 = 1;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V2;
impl Version for V2 {
    const VERSION: u8 = 2;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V3;
impl Version for V3 {
    const VERSION: u8 = 3;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V4;
impl Version for V4 {
    const VERSION: u8 = 4;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V5;
impl Version for V5 {
    const VERSION: u8 = 5;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V6;
impl Version for V6 {
    const VERSION: u8 = 6;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V7;
impl Version for V7 {
    const VERSION: u8 = 7;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V8;
impl Version for V8 {
    const VERSION: u8 = 8;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V9;
impl Version for V9 {
    const VERSION: u8 = 9;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V10;
impl Version for V10 {
    const VERSION: u8 = 10;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V11;
impl Version for V11 {
    const VERSION: u8 = 11;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V12;
impl Version for V12 {
    const VERSION: u8 = 12;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V13;
impl Version for V13 {
    const VERSION: u8 = 13;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V14;
impl Version for V14 {
    const VERSION: u8 = 14;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V15;
impl Version for V15 {
    const VERSION: u8 = 15;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V16;
impl Version for V16 {
    const VERSION: u8 = 16;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V17;
impl Version for V17 {
    const VERSION: u8 = 17;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V18;
impl Version for V18 {
    const VERSION: u8 = 18;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V19;
impl Version for V19 {
    const VERSION: u8 = 19;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
pub struct V20;
impl Version for V20 {
    const VERSION: u8 = 20;
    type Canvas = super::canvas::Canvas<{ Self::WIDTH }>;
}
// ... and so on up to V40, but im lazy
