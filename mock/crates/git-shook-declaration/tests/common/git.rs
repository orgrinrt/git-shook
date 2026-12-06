//! The declaration this repository ships, which reads.

use git_shook_declaration::declaration_text;
use renki_manifest::Toml;
use shook_schema::Declaration;
use shook_schema_testing::declared;

/// The declaration of this repository, which reads, handed to `f`.
pub fn git<R>(f: impl FnOnce(&Declaration<'_, Toml>) -> R) -> R {
    declared(declaration_text(), f)
}
