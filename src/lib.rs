// The THM binary format maps structs field-for-field onto the wire, so builder
// constructors legitimately take one argument per field and several records
// carry trailing padding bytes that clippy mistakes for a hand-rolled
// `non_exhaustive`. Allow both crate-wide rather than annotating every type.
#![allow(clippy::too_many_arguments, clippy::manual_non_exhaustive)]

pub mod thm;
