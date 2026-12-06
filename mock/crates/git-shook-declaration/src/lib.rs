//! The events git runs a hook for, as a front's declaration for `shook`.
//!
//! [`declaration_text`] is the text of a front's declaration in the shape
//! `shook-schema` reads: the front `git`, its door `hook`, each event git
//! documents a hook for, with whether git acts on the hook's exit status, which
//! events carry staged paths and which fix a standard input. This crate reads
//! none of it; a reader hands it to `shook_schema::Declaration::read`.
//!
//! Nothing here allocates, and the crate depends on nothing.

#![no_std]
#![forbid(unsafe_code)]

/// The text of the front's declaration.
pub const fn declaration_text() -> &'static str {
    include_str!("../git.toml")
}
