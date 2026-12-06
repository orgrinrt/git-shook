//! What `check` answers for a manifest against the declaration of this
//! repository.

use git_shook_declaration::declaration_text;
use shook_schema_testing::{checked as check_against, manifest};

/// One row named `a` running `a` on the `git` event `event`, with `extra`
/// lines after its `run`, as a manifest.
pub fn row_on(event: &str, extra: &str) -> String {
    manifest("git", event, extra)
}

/// What `check` answers for `manifest`: `None` where it passes, else the
/// refusal's key and its fault as its debug words.
pub fn checked(manifest: &str) -> Option<(String, String)> {
    check_against(declaration_text(), manifest).map(|(key, fault, _)| (key, fault))
}
