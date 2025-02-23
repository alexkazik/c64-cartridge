use crate::borrowed_or_owned::BorrowedOrOwned;
use crate::chip_type::ChipType;
use crate::error::ParseError;
use crate::position::Position;
use yael::{u16be, u32be};

/// A chip header (in memory/on disk representation).
///
/// This structure is identical to what is on disk/in memory.
///
/// The [`RawChip::default`] is everything zero (i.e. no signature set).
#[derive(Clone, Default, Debug)]
#[repr(C)]
pub struct RawChip {
    /// Contained ROM signature "CHIP"
    pub signature: [u8; 4],
    /// Total packet length (ROM image size and header combined)
    pub total_packet_length: u32be,
    /// Chip type
    /// - 0 - ROM
    /// - 1 - RAM, no ROM data
    /// - 2 - Flash ROM
    pub chip_type: u16be,
    /// Bank number
    pub bank_number: u16be,
    /// Starting load address
    pub start_address: u16be,
    /// ROM image/RAM size in bytes (typically 0x2000 or 0x4000)
    pub chip_size: u16be,
}

impl RawChip {
    /// The signature of a "CHIP".
    pub const SIGNATURE: &'static [u8; 4] = b"CHIP";

    /// Return itself as a u8 array.
    #[inline]
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; 16] {
        unsafe { &*(core::ptr::from_ref(self).cast()) }
    }

    /// Return itself as a mutable u8 array.
    ///
    /// This is safe because all bit combinations of all bytes are
    /// legal [`RawChip`]s, though many are not valid (see [`check`](RawChip::check)).
    #[inline]
    #[must_use]
    pub fn as_mut_bytes(&mut self) -> &mut [u8; 16] {
        unsafe { &mut *(core::ptr::from_mut(self).cast()) }
    }

    /// Check the chip header.
    ///
    /// It's checked:
    /// - if the `total_packet_length` is not too small (for header and ROM)
    /// - the `signature` match
    /// - `chip_size` > 0
    /// - `start_address` + `chip_size` <= 64 KiB
    /// - `chip_type` is valid
    ///
    /// In case of an error [`ParseError::InvalidData`] is returned.
    ///
    /// The `total_packet_length` (i.e. offset to the next chip) will be returned as an usize.
    pub fn check(&self) -> Result<usize, ParseError> {
        let chip_size = self.chip_size.get();
        let start_address = self.start_address.get();

        if &self.signature != RawChip::SIGNATURE
            || chip_size == 0
            || u32::from(start_address) + u32::from(chip_size) > 0x1_00_00
        {
            return Err(ParseError::InvalidData);
        }

        let Ok(total_packet_length) = self.total_packet_length.get().try_into() else {
            return Err(ParseError::InvalidData);
        };

        match ChipType::try_from(self.chip_type.get()) {
            Ok(ChipType::Rom | ChipType::FlashRom) => {
                if total_packet_length < size_of::<RawChip>() + usize::from(chip_size) {
                    return Err(ParseError::InvalidData);
                }
            }
            Ok(ChipType::Ram) => {
                if total_packet_length < size_of::<RawChip>() {
                    return Err(ParseError::InvalidData);
                }
            }
            Err(_) => return Err(ParseError::InvalidData),
        }

        Ok(total_packet_length)
    }

    #[inline]
    pub(crate) fn read<const A: bool>(data: &[u8]) -> BorrowedOrOwned<'_, RawChip> {
        if A {
            BorrowedOrOwned::Borrowed(
                // Safety: the caller of parse_crt_aligned guarantees correct alignment
                unsafe {
                    #[allow(clippy::cast_ptr_alignment)]
                    &*(core::ptr::from_ref(data).cast::<RawChip>())
                },
            )
        } else {
            let mut header = RawChip::default();
            header
                .as_mut_bytes()
                .copy_from_slice(&data[..size_of::<RawChip>()]);
            BorrowedOrOwned::Owned(header)
        }
    }
}

/// A (simplified) chip header.
///
/// All checked (and no longer useful) fields are removed.
#[derive(Clone, Debug, Default)]
pub struct Chip {
    /// Chip type
    pub chip_type: ChipType,
    /// Bank number
    pub bank_number: u16,
    /// Starting load address
    pub start_address: u16,
    /// ROM image/RAM size in bytes (typically 0x2000 or 0x4000)
    pub chip_size: u16,
}

impl TryFrom<&RawChip> for Chip {
    type Error = ParseError;

    /// Convert [`RawChip`] into [`Chip`].
    ///
    /// Does fail with [`ParseError::InvalidData`] when `chip_type` is invalid.
    ///
    /// No other properties are checked, see [`RawChip::check()`].
    #[inline]
    fn try_from(value: &RawChip) -> Result<Self, Self::Error> {
        Ok(Chip {
            chip_type: ChipType::try_from(value.chip_type.get())?,
            bank_number: value.bank_number.get(),
            start_address: value.start_address.get(),
            chip_size: value.chip_size.get(),
        })
    }
}

/// A minimal, chip header for 8 KiB only ROM banking.
#[derive(Clone, Debug)]
pub struct Chip8K {
    /// Chip type
    pub chip_type: ChipType,
    /// Bank number
    pub bank_number: u16,
    /// Position, Low for start address 0x8000, High for start address 0xa000 or 0xe000.
    pub position: Position,
}

impl From<&Chip> for RawChip {
    /// Converts a `&Chip` into a `RawChip`.
    ///
    /// The `total_packet_length` is the length of the header itself for RAM, but increased
    /// by `chip_size` (padded to a multiple of 4 if needed) for (Flash-)ROM.
    ///
    /// All other fields are simply copied or filled with expected defaults.
    fn from(value: &Chip) -> Self {
        #[allow(clippy::cast_possible_truncation)]
        Self {
            signature: *Self::SIGNATURE,
            total_packet_length: if value.chip_type == ChipType::Ram {
                u32be::new(size_of::<RawChip>() as u32)
            } else {
                u32be::new(size_of::<RawChip>() as u32 + ((u32::from(value.chip_size) + 3) & !3))
            },
            chip_type: u16be::new(value.chip_type.into_u16()),
            bank_number: u16be::new(value.bank_number),
            start_address: u16be::new(value.start_address),
            chip_size: u16be::new(value.chip_size),
        }
    }
}
