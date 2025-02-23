[![Dependency status](https://deps.rs/repo/github/alexkazik/c64-cartridge/status.svg)](https://deps.rs/repo/github/alexkazik/c64-cartridge)
[![crates.io](https://img.shields.io/crates/v/c64-cartridge.svg)](https://crates.io/crates/c64-cartridge)
[![Downloads](https://img.shields.io/crates/d/c64-cartridge.svg)](https://crates.io/crates/c64-cartridge)
[![Github stars](https://img.shields.io/github/stars/alexkazik/c64-cartridge.svg?logo=github)](https://github.com/alexkazik/c64-cartridge/stargazers)
[![License](https://img.shields.io/crates/l/c64-cartridge.svg)](./LICENSE)

# crate c64-cartridge

<!-- cargo-rdme start -->

A parser for the [C64's cartridge format](https://ist.uwaterloo.ca/~schepers/formats/CRT.TXT).

The parser requires that the whole file must be in ram.

To check a cartridge step by step read [`RawCartridge`] and [`RawChip`] and use their check functions.

The library is `no_std`.

## Example

```rust
let (cartridge, data) = parse_crt(crt_file_slice)?;

// convert to the "usual 8 KiB ROM banking"
let Some(data) = data.into_8k_baking() else { panic!("crt contains RAM and/or not the usual 8 KiB ROM banking") };

// calculate max bank (the unwrap is safe because data guarantees at lest one chip)
let max_bank = data.iter().map(|(chip, _)| chip.bank_number).max().unwrap() as usize;

// create a single memory of all ROM banks
let mut all = vec![0xff; (max_bank + 1) * 0x4000];
for (chip, data) in data {
    let mut ofs = chip.bank_number as usize * 0x4000;
    if chip.position == Position::High {
        ofs += 0x2000;
    }
    all[ofs..ofs + 0x2000].copy_from_slice(data);
}
```

## Features

- `default`: `alloc`
- `alloc`: Enable [`Data::check_overlap`] and [`Data8K::check_overlap`].

### Usage
With defaults (`alloc`):
```toml
[dependencies]
c64-cartridge = "0.1"
```

Without defaults (`alloc`):
```toml
[dependencies]
c64-cartridge = { version = "0.1", default-features = false }
```

<!-- cargo-rdme end -->
