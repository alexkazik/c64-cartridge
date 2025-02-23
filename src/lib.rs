#![no_std]
#![cfg_attr(docsrs, feature(doc_auto_cfg))]
#![deny(clippy::unwrap_used)]
#![warn(missing_docs)]
// enable some pedantic clippy lints
#![warn(clippy::pedantic)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::module_name_repetitions)]

//! A parser for the [C64's cartridge format](https://ist.uwaterloo.ca/~schepers/formats/CRT.TXT).
//!
//! The parser requires that the whole file must be in ram.
//!
//! To check a cartridge step by step read [`RawCartridge`] and [`RawChip`] and use their check functions.
//!
//! The library is `no_std`.
//!
//! # Example
//!
//! ```no_run
//! # use c64_cartridge::{parse_crt, ParseError, Position};
//! # fn test() -> Result<(), ParseError> {
//! # let crt_file_slice = b"";
//! let (cartridge, data) = parse_crt(crt_file_slice)?;
//!
//! // convert to the "usual 8 KiB ROM banking"
//! let Some(data) = data.into_8k_baking() else { panic!("crt contains RAM and/or not the usual 8 KiB ROM banking") };
//!
//! // calculate max bank (the unwrap is safe because data guarantees at lest one chip)
//! let max_bank = data.iter().map(|(chip, _)| chip.bank_number).max().unwrap() as usize;
//!
//! // create a single memory of all ROM banks
//! let mut all = vec![0xff; (max_bank + 1) * 0x4000];
//! for (chip, data) in data {
//!     let mut ofs = chip.bank_number as usize * 0x4000;
//!     if chip.position == Position::High {
//!         ofs += 0x2000;
//!     }
//!     all[ofs..ofs + 0x2000].copy_from_slice(data);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # Features
//!
//! - `default`: `alloc`
//! - `alloc`: Enable [`Data::check_overlap`] and [`Data8K::check_overlap`].
//!
//! ## Usage
//! With defaults (`alloc`):
//! ```toml
//! [dependencies]
//! c64-cartridge = "0.5"
//! ```
//!
//! Without defaults (`alloc`):
//! ```toml
//! [dependencies]
//! c64-cartridge = { version = "0.5", default-features = false }
//! ```

#[cfg(feature = "alloc")]
extern crate alloc;

mod borrowed_or_owned;
mod cartridge;
mod cartridge_type;
mod chip;
mod chip_type;
mod data;
mod error;
mod iter;
mod parser;
mod position;

pub use crate::cartridge::{Cartridge, RawCartridge};
pub use crate::cartridge_type::CartridgeType;
pub use crate::chip::{Chip, Chip8K, RawChip};
pub use crate::chip_type::ChipType;
pub use crate::data::{Data, Data8K};
pub use crate::error::ParseError;
pub use crate::iter::{Iter, Iter8K};
pub use crate::parser::{parse_crt, parse_crt_aligned};
pub use crate::position::Position;

#[cfg(feature = "alloc")]
#[cfg(test)]
mod test {
    use crate::{parse_crt, parse_crt_aligned, Cartridge, CartridgeType, ChipType, Data, Position};
    use alloc::vec;
    use alloc::vec::Vec;

    const EXAMPLE_HEAD: [u8; 80] = [
        0x43, 0x36, 0x34, 0x20, 0x43, 0x41, 0x52, 0x54, 0x52, 0x49, 0x44, 0x47, 0x45, 0x20, 0x20,
        0x20, 0x00, 0x00, 0x00, 0x40, 0x01, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x41, 0x54, 0x54, 0x41, 0x43, 0x4B, 0x20, 0x4F, 0x46, 0x20, 0x54, 0x48, 0x45,
        0x20, 0x4D, 0x55, 0x54, 0x41, 0x4E, 0x54, 0x20, 0x43, 0x41, 0x4D, 0x45, 0x4C, 0x53, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x43, 0x48, 0x49, 0x50, 0x00, 0x00, 0x20, 0x10, 0x00, 0x00, 0x00,
        0x00, 0x80, 0x00, 0x20, 0x00,
    ];
    const BUFFER_SIZE: usize = EXAMPLE_HEAD.len() + 8192;

    #[test]
    fn test() {
        // create a buffer which is aligned to u32 (should be anyways but can't be sure)
        let mut crt = vec![0u8; BUFFER_SIZE + 2 * align_of::<u32>()];
        let crt = crt.as_mut_slice();
        let offset = crt.as_ptr().align_offset(align_of::<u32>());
        assert!(
            offset <= align_of::<u32>(),
            "crt not alignable, this shouldn't happen"
        );
        let crt = &mut crt[offset..offset + BUFFER_SIZE];

        // fill with example data
        crt[0..EXAMPLE_HEAD.len()].copy_from_slice(&EXAMPLE_HEAD);

        // make readonly
        #[allow(clippy::useless_asref)]
        let crt = crt.as_ref();

        // check both parse functions
        check(parse_crt(crt).unwrap_or_else(|_| panic!("unable to parse crt")));
        check(unsafe { parse_crt_aligned(crt) }.unwrap_or_else(|_| panic!("unable to parse crt")));
    }

    fn check<const A: bool>(input: (Cartridge, Data<A>)) {
        let (cartridge, data) = input;
        assert_eq!(cartridge.cartridge_hardware_type, CartridgeType::Generic);
        assert!(!cartridge.exrom_line);
        assert!(cartridge.game_line);
        assert_eq!(cartridge.name(), b"ATTACK OF THE MUTANT CAMELS");

        let Some(data) = data.into_8k_baking() else {
            panic!("crt contains RAM and/or not the usual 8 KiB ROM banking")
        };

        let data = data.iter().collect::<Vec<_>>();
        assert_eq!(data.len(), 1);
        let (chip, rom) = &data[0];
        assert_eq!(chip.chip_type, ChipType::Rom);
        assert_eq!(chip.bank_number, 0);
        assert_eq!(chip.position, Position::Low);
        assert_eq!(rom.len(), 8192);
    }
}
