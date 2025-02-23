use crate::chip::{Chip, Chip8K, RawChip};
use crate::chip_type::ChipType;
use crate::position::Position;
use core::iter::FusedIterator;

/// The iterator over all [`Chip`]s with their data in the cartridge.
#[derive(Clone)]
pub struct Iter<'a, const A: bool> {
    pub(crate) data: &'a [u8],
}

impl<'a, const A: bool> Iterator for Iter<'a, A> {
    type Item = (Chip, Option<&'a [u8]>);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.data.is_empty() {
            return None;
        }

        let raw_header = RawChip::read::<A>(self.data);

        // Safety: this is already checked to fit into an usize (due to the previous call to RawChip::check())
        let total_packet_length = raw_header.total_packet_length.get() as usize;

        // Safety: this is already checked to be infallible (due to the previous call to RawChip::check())
        let header = unsafe { Chip::try_from(raw_header.as_ref()).unwrap_unchecked() };

        let rom_data = if header.chip_type == ChipType::Ram {
            // Type RAM -> no data is provided
            None
        } else {
            // Type ROM or Flash ROM -> does contains data
            Some(&self.data[size_of::<RawChip>()..size_of::<RawChip>() + header.chip_size as usize])
        };

        self.data = &self.data[total_packet_length..];

        Some((header, rom_data))
    }
}

impl<const A: bool> FusedIterator for Iter<'_, A> {}

/// The iterator over all [`Chip8K`]s with their data in the cartridge.
#[derive(Clone)]
pub struct Iter8K<'a, const A: bool> {
    pub(crate) next: Option<(Chip8K, &'a [u8; 8192])>,
    pub(crate) iter: Iter<'a, A>,
}

impl<'a, const A: bool> Iterator for Iter8K<'a, A> {
    type Item = (Chip8K, &'a [u8; 8192]);

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(next) = self.next.take() {
            return Some(next);
        }
        let (c, d) = self.iter.next()?;
        // Safety: we checked before that it's there
        let d = unsafe { d.unwrap_unchecked() };
        if c.chip_size == 0x4000 {
            self.next = Some((
                Chip8K {
                    bank_number: c.bank_number,
                    chip_type: c.chip_type,
                    position: Position::High,
                },
                // Safety: `d` is the exact len as `chip_size`
                unsafe { &*(d[8192..].as_ptr().cast()) },
            ));
        }
        Some((
            Chip8K {
                bank_number: c.bank_number,
                chip_type: c.chip_type,
                position: if c.start_address == 0x8000 {
                    Position::Low
                } else {
                    Position::High
                },
            },
            // Safety: `d` is the exact len as `chip_size`
            unsafe { &*(d[..8192].as_ptr().cast()) },
        ))
    }
}

impl<const A: bool> FusedIterator for Iter8K<'_, A> {}
