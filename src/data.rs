use crate::chip::{Chip, Chip8K};
use crate::iter::{Iter, Iter8K};

/// The data of a [`Cartridge`](crate::cartridge::Cartridge).
///
/// It does contain at least one [`Chip`] if used as an iterator.
#[derive(Clone, Copy)]
pub struct Data<'a, const A: bool> {
    pub(crate) data: &'a [u8],
}

impl<'a, const A: bool> IntoIterator for Data<'a, A> {
    type Item = (Chip, Option<&'a [u8]>);
    type IntoIter = Iter<'a, A>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        Iter { data: self.data }
    }
}

impl<'a, const A: bool> Data<'a, A> {
    /// Returns an iterator over the data in the [`Cartridge`](crate::cartridge::Cartridge).
    ///
    /// This is done by calling `self.into_iter()`.
    #[inline]
    #[must_use]
    pub fn iter(self) -> Iter<'a, A> {
        self.into_iter()
    }

    /// Convert this iterator into one over the "usual" 8 KiB ROM banks.
    ///
    /// It's required that:
    /// - only ROM and FLASH ROM banks (no RAM)
    /// - either the bank is 16 KiB and starts at 0x8000 or
    /// - the bank is 8 KiB and starts at 0x8000, 0xa000 or 0xe000
    ///
    /// It allows to iterate over ([`Chip8K`], `&[u8; 8192]`).
    ///
    /// The 16 KiB banks are split into two by the iterator.
    /// The start address is converted into Low/High bank position.
    ///
    /// It is not checked if multiple chips "occupy" the same bank/address.
    /// Please use [`Data8K::check_overlap`] to check for that, which requires feature `alloc`.
    #[must_use]
    pub fn into_8k_baking(self) -> Option<Data8K<'a, A>> {
        // check if all banks do conform to the usual 8k/16k type
        if !self.iter().all(|(c, d)| {
            if d.is_none() {
                // does not contain data
                false
            } else if c.chip_size == 0x2000 {
                // is 8KiB, check for correct start address
                [0x8000, 0xa000, 0xe000].contains(&c.start_address)
            } else if c.chip_size == 0x4000 {
                // is 16KiB, check for correct start address
                c.start_address == 0x8000
            } else {
                // incorrect size
                false
            }
        }) {
            return None;
        }

        Some(Data8K { data: self })
    }
}

/// The data of a [`Cartridge`](crate::cartridge::Cartridge).
///
/// It does contain at least one [`Chip8K`] if used as an iterator.
///
/// Use [`Data::into_8k_baking`] to create it.
#[derive(Clone, Copy)]
pub struct Data8K<'a, const A: bool> {
    pub(crate) data: Data<'a, A>,
}

impl<'a, const A: bool> Data8K<'a, A> {
    /// Returns an iterator over the "usual" data in the [`Cartridge`](crate::cartridge::Cartridge).
    ///
    /// This is done by calling `self.into_iter()`.
    #[inline]
    #[must_use]
    pub fn iter(self) -> Iter8K<'a, A> {
        self.into_iter()
    }
}

impl<'a, const A: bool> IntoIterator for Data8K<'a, A> {
    type Item = (Chip8K, &'a [u8; 8192]);
    type IntoIter = Iter8K<'a, A>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        Iter8K {
            next: None,
            iter: self.data.into_iter(),
        }
    }
}

#[cfg(feature = "alloc")]
mod feature_alloc {
    use crate::data::{Data, Data8K};
    use crate::position::Position;
    use alloc::collections::BTreeMap;
    use alloc::vec::Vec;
    use core::ops::RangeInclusive;

    impl<const A: bool> Data<'_, A> {
        /// Check if two chips overlap.
        ///
        /// In case of an overlap the bank number and the two ranges (inclusive) of the first overlap are returned.
        ///
        /// Please be aware that 0xa000..=0xbfff and 0xe000..=0xffff do not overlap, even though
        /// both usually refer to the same rom.
        ///
        /// For the "usual" banking use [`Data::into_8k_baking`] and [`Data8K::check_overlap`].
        pub fn check_overlap(self) -> Result<(), (u16, RangeInclusive<u16>, RangeInclusive<u16>)> {
            let mut addresses = BTreeMap::new();

            for (chip, _) in self {
                let range = chip.start_address..=(chip.start_address + (chip.chip_size - 1));
                let bank = addresses.entry(chip.bank_number).or_insert(Vec::new());
                if let Some(overlap) = bank
                    .iter()
                    .find(|b: &&RangeInclusive<u16>| intersect(b, &range))
                {
                    return Err((chip.bank_number, overlap.clone(), range));
                }
                bank.push(range);
            }

            Ok(())
        }
    }

    fn intersect(a: &RangeInclusive<u16>, b: &RangeInclusive<u16>) -> bool {
        if a.start() <= b.start() {
            // a.start is smaller
            b.start() <= a.end()
        } else {
            // b.start is smaller
            a.start() <= b.end()
        }
    }

    #[test]
    fn test_intersect() {
        fn run(a: RangeInclusive<u16>, b: RangeInclusive<u16>, c: bool) {
            assert_eq!(intersect(&a, &b), c);
            assert_eq!(intersect(&b, &a), c);
        }

        // no intersection
        run(0..=10, 20..=30, false);

        // intersection in one point
        run(0..=15, 15..=30, true);

        // intersection
        run(0..=20, 10..=30, true);

        // exact match
        run(0..=30, 0..=30, true);

        // same start
        run(0..=30, 0..=10, true);

        // same end
        run(0..=30, 10..=30, true);
    }

    impl<const A: bool> Data8K<'_, A> {
        /// Check if two chips overlap.
        ///
        /// In case of an overlap the bank number and the position ([`Low`](Position::Low)/[`High`](Position::High)) of the first overlap is returned.
        pub fn check_overlap(self) -> Result<(), (u16, Position)> {
            let mut addresses = Vec::new();

            for (chip, _) in self {
                let to_check = (chip.bank_number, chip.position);
                if addresses.contains(&to_check) {
                    return Err(to_check);
                }
                addresses.push(to_check);
            }

            Ok(())
        }
    }
}
