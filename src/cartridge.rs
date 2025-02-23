use crate::borrowed_or_owned::BorrowedOrOwned;
use crate::cartridge_type::CartridgeType;
use crate::error::ParseError;
use yael::{u16be, u32be};

macro_rules! fn_name {
    () => {
        /// Retrieves the name without the trailing null characters.
        #[must_use]
        pub fn name(&self) -> &[u8] {
            if let Some(len) = self.name.iter().rposition(|&x| x != 0) {
                &self.name[..=len]
            } else {
                &[]
            }
        }

        /// Set the name.
        ///
        /// Should contain uppercase ASCII.
        ///
        /// Trailing null characters are added if required.
        ///
        /// Will fail when the input is over 32 bytes.
        #[allow(clippy::result_unit_err)]
        pub fn set_name<T: AsRef<[u8]>>(&mut self, name: T) -> Result<(), ()> {
            let name = name.as_ref();

            if name.len() <= 32 {
                self.name[..name.len()].copy_from_slice(name);
                self.name[name.len()..].fill(0);

                Ok(())
            } else {
                Err(())
            }
        }
    };
}

/// The cartridge header (in memory/on disk representation).
///
/// This structure is identical to what is on disk/in memory.
///
/// The [`RawCartridge::default`] is everything zero (i.e. no signature set).
#[derive(Clone, Default, Debug)]
#[repr(C)]
pub struct RawCartridge {
    /// 16-byte cartridge signature "C64 CARTRIDGE" (padded with space characters)
    pub signature: [u8; 16],
    /// File header length. The default (also the minimum) value is 0x40.
    pub file_header_length: u32be,
    /// Cartridge version (presently `0x01_00`)
    pub cartridge_version: u16be,
    /// Cartridge hardware type
    pub cartridge_hardware_type: u16be,
    /// Cartridge port EXROM line status
    /// - 0 - inactive
    /// - 1 - active
    pub exrom_line: u8,
    /// Cartridge port GAME line status
    /// - 0 - inactive
    /// - 1 - active
    pub game_line: u8,
    /// Reserved for future use
    pub reserved: [u8; 6],
    /// 32-byte cartridge name (should be uppercase ASCII, padded with null characters)
    pub name: [u8; 32],
}

impl RawCartridge {
    /// The signature of the "C64 CARTRIDGE" (space padded).
    pub const SIGNATURE: &'static [u8; 16] = b"C64 CARTRIDGE   ";

    /// The `cartridge_version` (presently `0x01_00`).
    pub const CARTRIDGE_VERSION: u16be = u16be::new(0x01_00);

    /// Return itself as a u8 array.
    #[inline]
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; 64] {
        unsafe { &*(core::ptr::from_ref(self).cast()) }
    }

    /// Return itself as a mutable u8 array.
    ///
    /// This is safe because all bit combinations of all bytes are
    /// legal [`RawCartridge`]s, though many are not valid (see [`check`](RawCartridge::check)).
    #[inline]
    #[must_use]
    pub fn as_mut_bytes(&mut self) -> &mut [u8; 64] {
        unsafe { &mut *(core::ptr::from_mut(self).cast()) }
    }

    fn_name!();

    /// Check the cartridge header.
    ///
    /// The following errors can occur:
    /// - `signature` mismatch ([`ParseError::InvalidSignature`])
    /// - `cartridge_version` mismatch ([`ParseError::InvalidVersion`])
    /// - `file_header_length` is too small ([`ParseError::InvalidData`])
    /// - `file_header_length` does not fit in a `usize` ([`ParseError::InvalidData`])
    /// - `exrom_line` and `game_line` values are not valid (other than 0 or 1) ([`ParseError::InvalidData`])
    ///
    /// The `file_header_length` (i.e. offset to the first chip) will be returned as an usize.
    pub fn check(&self) -> Result<usize, ParseError> {
        if &self.signature != RawCartridge::SIGNATURE {
            return Err(ParseError::InvalidSignature);
        } else if self.cartridge_version != Self::CARTRIDGE_VERSION {
            return Err(ParseError::InvalidVersion);
        }

        let file_header_length: usize = self
            .file_header_length
            .get()
            .try_into()
            .map_err(|_| ParseError::InvalidData)?;

        if file_header_length < size_of::<RawCartridge>()
            || self.exrom_line > 1
            || self.game_line > 1
        {
            return Err(ParseError::InvalidData);
        }

        Ok(file_header_length)
    }

    #[inline]
    pub(crate) fn read<const A: bool>(data: &[u8]) -> BorrowedOrOwned<'_, RawCartridge> {
        if A {
            BorrowedOrOwned::Borrowed(
                // Safety: the caller of parse_crt_aligned guarantees correct alignment
                unsafe {
                    #[allow(clippy::cast_ptr_alignment)]
                    &*(core::ptr::from_ref(data).cast::<RawCartridge>())
                },
            )
        } else {
            let mut header = RawCartridge::default();
            header
                .as_mut_bytes()
                .copy_from_slice(&data[..size_of::<RawCartridge>()]);
            BorrowedOrOwned::Owned(header)
        }
    }
}

/// The (simplified) cartridge header.
///
/// All checked (and no longer useful) fields are removed.
#[derive(Clone, Debug, Default)]
pub struct Cartridge {
    /// Cartridge hardware type
    pub cartridge_hardware_type: CartridgeType,
    /// Cartridge port EXROM line status
    pub exrom_line: bool,
    /// Cartridge port GAME line status
    pub game_line: bool,
    /// 32-byte cartridge name (should be uppercase ASCII, padded with null characters)
    pub name: [u8; 32],
}

impl Cartridge {
    fn_name!();
}

impl From<&RawCartridge> for Cartridge {
    #[inline]
    fn from(value: &RawCartridge) -> Self {
        Cartridge {
            cartridge_hardware_type: CartridgeType(value.cartridge_hardware_type.get()),
            exrom_line: value.exrom_line != 0,
            game_line: value.game_line != 0,
            name: value.name,
        }
    }
}

impl From<Cartridge> for RawCartridge {
    /// Converts a `&Cartridge` into a `RawCartridge`.
    ///
    /// The `file_header_length` is set to the size of `RawCartridge`.
    ///
    /// All other fields are simply copied or filled with expected defaults.
    fn from(value: Cartridge) -> Self {
        #[allow(clippy::cast_possible_truncation)]
        Self {
            signature: *Self::SIGNATURE,
            file_header_length: u32be::new(size_of::<RawCartridge>() as u32),
            cartridge_version: Self::CARTRIDGE_VERSION,
            cartridge_hardware_type: u16be::new(value.cartridge_hardware_type.0),
            exrom_line: value.exrom_line.into(),
            game_line: value.game_line.into(),
            reserved: [0; 6],
            name: value.name,
        }
    }
}
