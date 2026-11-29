//! Acorn Atom emulator.
//!
//! The code is split with a strict dependency direction:
//! `ui` -> `machine` -> `cpu`. The 6502 lives in its own crate, `m6502`
//! (<https://github.com/harrowm/m6502>, on crates.io), which knows nothing about
//! the Atom and is shared with other emulators; it is re-exported here as `cpu`.

pub use m6502 as cpu;
pub mod machine;
