use c64_cartridge::{Cartridge, RawCartridge};

#[test]
fn test_name_raw() {
    run_test(RawCartridge::default());
}

#[test]
fn test_name() {
    run_test(Cartridge::default());
}

// trait to unify both cartridges for the case of get/set name
trait Name {
    fn name(&self) -> &[u8];
    fn set_name<T: AsRef<[u8]>>(&mut self, name: T) -> Result<(), ()>;
}

impl Name for RawCartridge {
    fn name(&self) -> &[u8] {
        self.name()
    }

    fn set_name<T: AsRef<[u8]>>(&mut self, name: T) -> Result<(), ()> {
        self.set_name(name)
    }
}

impl Name for Cartridge {
    fn name(&self) -> &[u8] {
        self.name()
    }

    fn set_name<T: AsRef<[u8]>>(&mut self, name: T) -> Result<(), ()> {
        self.set_name(name)
    }
}

fn run_test<T: Name>(mut crt: T) {
    const NAMES: &[(bool, &[u8])] = &[
        (true, b"HELLO"),
        (true, b""),
        (true, b" "),
        (true, b"WORLD"),
        (true, b"THIS IS PRETTY LOOOOOOOOOOOOONG"),
        (true, b"THIS IS VERYYYYYYY LOOOOOOOOOONG"),
        (false, b"THIS IS TOOOOOOOOOO LOOOOOOOOOONG"),
    ];

    for (ok, name) in NAMES.iter().copied() {
        assert_eq!(ok, crt.set_name(name).is_ok());
        if ok {
            assert_eq!(name, crt.name());
        }
    }
}
