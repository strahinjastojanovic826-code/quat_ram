use core::fmt;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum CpuError {
    /// Requested register index does not exist (valid range: 0..=3)
    InvalidRegister,
    /// Requested RAM address is out of bounds
    InvalidAddress,
    /// Value exceeds 2-bit quat range (must be 0..=3 or bit values 0/1)
    InvalidValue,
    /// CPU execution has halted
    Halted,
    /// Unknown mnemonic or malformed assembly statement
    InvalidInstruction,
    /// Referenced label was never declared
    UndefinedLabel,
    /// Label name was declared more than once
    DuplicateLabel,
    /// Execution paused because PC hit a debugger breakpoint
    BreakpointHit,
}

impl fmt::Display for CpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRegister => write!(f, "Requested register index does not exist (valid range: 0..=3)"),
            Self::InvalidAddress => write!(f, "Requested RAM address is out of bounds"),
            Self::InvalidValue => write!(f, "Value exceeds 2-bit quat range (must be 0..=3 or bit values 0/1)"),
            Self::Halted => write!(f, "CPU execution has halted"),
            Self::InvalidInstruction => write!(f, "Invalid or unknown quaternary instruction"),
            Self::UndefinedLabel => write!(f, "Referenced assembly label is undefined"),
            Self::DuplicateLabel => write!(f, "Duplicate assembly label definition"),
            Self::BreakpointHit => write!(f, "Execution stopped at debugger breakpoint"),
        }
    }
}

impl std::error::Error for CpuError {}