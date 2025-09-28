use crate::version::Version;

pub enum Mode {
    /// The data contains only characters 0 to 9.
    Numeric,
    /// The data contains only uppercase letters (A–Z), numbers (0–9) and a few
    /// punctuations marks (space, `$`, `%`, `*`, `+`, `-`, `.`, `/`, `:`).
    Alphanumeric,
    /// The data contains arbitrary binary data.
    Byte,
}

impl Mode {
    /// Computes the number of bits needed to some data of a given raw length.
    /// Raw length is the number of characters (for Numeric and Alphanumeric)
    /// or bytes (for Byte) in the original data.
    pub const fn data_bits_count(&self, raw_data_len: usize) -> usize {
        match self {
            Self::Numeric => (raw_data_len * 10 + 2) / 3,
            Self::Alphanumeric => (raw_data_len * 11 + 1) / 2,
            Self::Byte => raw_data_len * 8,
        }
    }
    pub const fn mode_indicator(&self) -> u8 {
        match self {
            Self::Numeric => 0b0001,
            Self::Alphanumeric => 0b0010,
            Self::Byte => 0b0100,
        }
    }
}

pub struct Segment<'a> {
    mode: Mode,
    data: &'a [u8],
}

impl<'a> Segment<'a> {
    /// TODO: Document
    pub fn new_numeric(data: &'a [u8]) -> Option<Segment<'a>> {
        for &b in data {
            if !(b'0'..=b'9').contains(&b) {
                return None;
            }
        }
        Some(Segment {
            mode: Mode::Numeric,
            data,
        })
    }
    /// TODO: Document
    pub unsafe fn new_numeric_unchecked(data: &'a [u8]) -> Segment<'a> {
        Segment {
            mode: Mode::Numeric,
            data,
        }
    }
    /// TODO: Document
    pub fn new_alphanumeric(data: &'a [u8]) -> Option<Segment<'a>> {
        for &b in data {
            if !matches!(
                b,
                b'0'..=b'9'
                    | b'A'..=b'Z'
                    | b' '
                    | b'$'
                    | b'%'
                    | b'*'
                    | b'+'
                    | b'-'
                    | b'.'
                    | b'/'
                    | b':'
            ) {
                return None;
            }
        }
        Some(Segment {
            mode: Mode::Alphanumeric,
            data,
        })
    }
    /// TODO: Document
    pub unsafe fn new_alphanumeric_unchecked(data: &'a [u8]) -> Segment<'a> {
        Segment {
            mode: Mode::Alphanumeric,
            data,
        }
    }
    pub fn new_bytes(data: &'a [u8]) -> Segment<'a> {
        Segment {
            mode: Mode::Byte,
            data,
        }
    }
}

impl<'a> Segment<'a> {
    /// Computes the total number of bits needed to encode this segment
    pub const fn encoded_length<V: Version>(&self) -> usize {
        // Bits needed to encode the mode indicator
        let mode_bits_count = 4;
        // Bits needed to encode the length of the data
        let length_bits_count = match self.mode {
            Mode::Numeric => V::NUMERIC_LENGTH_BITS,
            Mode::Alphanumeric => V::ALPHANUMERIC_LENGTH_BITS,
            Mode::Byte => V::BYTE_LENGTH_BITS,
        };
        // Bits needed to encode the the data
        let data_bits_count = self.mode.data_bits_count(self.data.len());

        mode_bits_count + length_bits_count + data_bits_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_numeric_valid() {
        let data = b"0123456789";
        let segment = Segment::new_numeric(data);
        assert!(segment.is_some());
    }
    #[test]
    fn test_numeric_invalid() {
        let data = b"A";
        let segment = Segment::new_numeric(data);
        assert!(segment.is_none());
    }
    #[test]
    fn test_alphanumeric_valid() {
        let data = b"HELLO WORLD 123$%*+-./:";
        let segment = Segment::new_alphanumeric(data);
        assert!(segment.is_some());
    }
    #[test]
    fn test_alphanumeric_invalid() {
        let data = b"hello";
        let segment = Segment::new_alphanumeric(data);
        assert!(segment.is_none());
    }
}
