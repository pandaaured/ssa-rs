//! The module for typing.

/// Represents allowed types in our IR.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Type {
    Void,
    Int(u32),
    Ptr { addrspace: u32 }
    // There will be future additions here.
}
