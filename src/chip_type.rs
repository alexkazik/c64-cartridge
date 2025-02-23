use crate::ParseError;

/// Values for [`Chip`](crate::Chip).`chip_type`.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd)]
pub enum ChipType {
    /// ROM
    #[default]
    Rom = 0,
    /// RAM - no ROM data
    Ram = 1,
    /// Flash ROM
    FlashRom = 2,
}

impl ChipType {
    /// Convert the type into a raw value for use with the header.
    #[inline]
    #[must_use]
    pub const fn into_u16(self) -> u16 {
        self as u16
    }
}

impl TryFrom<u16> for ChipType {
    type Error = ParseError;

    /// Convert `u16` into [`ChipType`].
    ///
    /// Does fail with [`ParseError::InvalidData`] when `chip_type` is invalid.
    #[inline]
    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(ChipType::Rom),
            1 => Ok(ChipType::Ram),
            2 => Ok(ChipType::FlashRom),
            _ => Err(ParseError::InvalidData),
        }
    }
}

impl From<ChipType> for u16 {
    #[inline]
    fn from(value: ChipType) -> Self {
        value.into_u16()
    }
}
