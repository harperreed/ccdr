// ABOUTME: VCard parsing functionality for contact corruption detection.
// ABOUTME: Handles line unfolding, property parsing, and VCard format processing.

pub mod encoding;
pub mod properties;
pub mod vcard;

pub use encoding::*;
pub use properties::*;
pub use vcard::*;
