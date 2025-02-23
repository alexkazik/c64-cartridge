use crate::cartridge::{Cartridge, RawCartridge};
use crate::chip::RawChip;
use crate::data::Data;
use crate::error::ParseError;

/// Parse a crt.
///
/// This functions returns the [`Cartridge`] header of the crt and and the data, which can be
/// turned into an iterator over all [`Chip`](crate::chip::Chip)s and their contents.
///
/// Chip's of type RAM do not have data, others (ROM and Flash ROM) have a slice of
/// length `chip_size`.
///
/// A cartridge without any [`Chip`](crate::chip::Chip) will return [`ParseError::FileTooShort`] -
/// in other words the iterator yields at least one element.
///
/// All headers are checked for general correctness (but your application may only
/// support some specific instances).
///
/// It is not checked it multiple chips "occupy" the same bank/address.
/// Please use [`Data::check_overlap`] to check for that, which requires feature `alloc`.
#[inline]
pub fn parse_crt(data: &[u8]) -> Result<(Cartridge, Data<'_, false>), ParseError> {
    parse_gen(data)
}

/// Parse a crt from an aligned buffer.
///
/// Same as [`parse_crt`](parse_crt) except that the Cartridge and Chip headers
/// are not copied but read from a reference to the input buffer.
///
/// If the length one of the Chips is not a multiple of 4 this will fail with [`ParseError::Unaligned`].
///
/// If you don't know if the input buffer is aligned then do use [`parse_crt`](parse_crt)
/// instead as it copies the header into a separate, correctly aligned, buffer.
///
/// # Safety
///
/// You must ensure that the input is 32-bit aligned.
#[inline]
pub unsafe fn parse_crt_aligned(data: &[u8]) -> Result<(Cartridge, Data<'_, true>), ParseError> {
    parse_gen(data)
}

fn parse_gen<const A: bool>(data: &[u8]) -> Result<(Cartridge, Data<'_, A>), ParseError> {
    if data.len() < size_of::<RawCartridge>() {
        return Err(ParseError::FileTooShort);
    }

    let raw_header = RawCartridge::read::<A>(data);

    let file_header_length = raw_header.check()?;

    if data.len() <= file_header_length {
        return Err(ParseError::FileTooShort);
    }

    let header = Cartridge::from(raw_header.as_ref());

    let mut pos = file_header_length;
    while pos < data.len() {
        if A && (pos & 3) != 0 {
            return Err(ParseError::Unaligned);
        }

        if pos + size_of::<RawChip>() > data.len() {
            return Err(ParseError::FileTooShort);
        }

        pos += RawChip::read::<A>(&data[pos..]).check()?;

        if pos > data.len() {
            return Err(ParseError::FileTooShort);
        }
    }

    Ok((
        header,
        Data {
            data: &data[file_header_length..],
        },
    ))
}
