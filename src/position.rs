/// The position of a rom data within a bank.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Position {
    /// Represents a "Rom Low", with a start address of 0x8000.
    Low,
    /// Represents a "Rom High", with a start address of 0xa000 or 0xe000.
    High,
}
