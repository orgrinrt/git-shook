//! What the manual of git's hooks says of each event, as the tests hold the
//! declaration to it.
//!
//! Each entry is the event's name, whether a non-zero exit of the hook stops
//! what git runs it for, whether it carries the paths of what is staged, and
//! the word of the `Stdin` the front fixes for the hook's rows.
//!
//! An event blocks where the manual says a non-zero exit aborts, refuses or
//! prevents what the hook is run for. `reference-transaction` blocks at its
//! state `prepared` and ignores the exit at the other two. `proc-receive`
//! blocks: its exit decides the group of commands sent to it. `post-checkout`
//! does not: it cannot affect what the command did, though its exit becomes
//! the command's. `fsmonitor-watchman` does not: a failing hook makes git
//! check every file, and nothing stops. `post-rewrite` and `post-index-change`
//! do not: the manual names no effect of their exit.
//!
//! An event carries paths where the index holds the set a commit is about to
//! be made from: `pre-commit`, `pre-merge-commit`, `prepare-commit-msg` and
//! `commit-msg`, and `pre-applypatch`, whose default hook runs `pre-commit`.
//!
//! Git feeds a hook on stdin at `pre-push`, `pre-receive`, `post-receive`,
//! `post-rewrite` and `reference-transaction`, a line a ref, which every row
//! reads from its own copy: `replay`. At `proc-receive` it is the protocol
//! both ways, which the rows get as it is: `pass`. At every other event git
//! feeds nothing: `none`.

/// Name, whether it blocks, whether it carries paths, the stdin it fixes.
pub const EVENTS: [(&str, bool, bool, &str); 28] = [
    ("applypatch-msg", true, false, "none"),
    ("pre-applypatch", true, true, "none"),
    ("post-applypatch", false, false, "none"),
    ("pre-commit", true, true, "none"),
    ("pre-merge-commit", true, true, "none"),
    ("prepare-commit-msg", true, true, "none"),
    ("commit-msg", true, true, "none"),
    ("post-commit", false, false, "none"),
    ("pre-rebase", true, false, "none"),
    ("post-checkout", false, false, "none"),
    ("post-merge", false, false, "none"),
    ("pre-push", true, false, "replay"),
    ("pre-receive", true, false, "replay"),
    ("update", true, false, "none"),
    ("proc-receive", true, false, "pass"),
    ("post-receive", false, false, "replay"),
    ("post-update", false, false, "none"),
    ("reference-transaction", true, false, "replay"),
    ("push-to-checkout", true, false, "none"),
    ("pre-auto-gc", true, false, "none"),
    ("post-rewrite", false, false, "replay"),
    ("sendemail-validate", true, false, "none"),
    ("fsmonitor-watchman", false, false, "none"),
    ("p4-changelist", true, false, "none"),
    ("p4-prepare-changelist", true, false, "none"),
    ("p4-post-changelist", false, false, "none"),
    ("p4-pre-submit", true, false, "none"),
    ("post-index-change", false, false, "none"),
];
