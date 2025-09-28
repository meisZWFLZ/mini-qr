//! Error correction levels for QR codes.
//!
//! A trait-based system is so that error correction levels can be selected with generics,
//! which should in theory help the compiler to optimize and remove unnecessary code.

/// Error correction levels.
pub enum Level {
    Low = 0,
    Medium = 1,
    Quartile = 2,
    High = 3,
}

/// Error correction level for QR codes.
/// Should not be used directly; use the specific level structs instead.
pub trait LevelTrait {
    const LEVEL: Level;
}

/// Low error correction. Allows up to 7% of wrong blocks.
pub struct Low;
impl LevelTrait for Low {
    const LEVEL: Level = Level::Low;
}
/// Medium error correction. Allows up to 15% of wrong blocks.
pub struct Medium;
impl LevelTrait for Medium {
    const LEVEL: Level = Level::Medium;
}

/// Quartile error correction. Allows up to 25% of wrong blocks.
pub struct Quartile;
impl LevelTrait for Quartile {
    const LEVEL: Level = Level::Quartile;
}

/// High error correction. Allows up to 30% of wrong blocks.
pub struct High;
impl LevelTrait for High {
    const LEVEL: Level = Level::High;
}
