//! Conditional bridge to the private local `pro/` module (never present in open-source builds).
#[cfg(pro_edition)]
include!(concat!(env!("OUT_DIR"), "/pro_entry.rs"));
