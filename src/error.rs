use core::error::Error;
use core::fmt::{Debug, Display, Formatter};

/// Possible errors while parsing the crt.
#[derive(Debug)]
#[non_exhaustive]
pub enum ParseError {
    /// File too short, either less than the headers say or doesn't contain a single chip.
    FileTooShort,
    /// Invalid signature in the cartridge.
    InvalidSignature,
    /// Invalid version.
    InvalidVersion,
    /// Invalid data: e.g. invalid size/start address or missing chip signature.
    InvalidData,
    /// Unaligned
    ///
    /// This can only happen when using [`parse_crt_aligned`](crate::parse_crt_aligned) and
    /// the length of a chip is not multiple of 4, which they usually are.
    Unaligned,
}

impl ParseError {
    /// The error as a str.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FileTooShort => "File too short",
            Self::InvalidSignature => "Invalid signature",
            Self::InvalidVersion => "Invalid version",
            Self::InvalidData => "Invalid data",
            Self::Unaligned => "Unaligned",
        }
    }
}

impl Display for ParseError {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Error for ParseError {}
