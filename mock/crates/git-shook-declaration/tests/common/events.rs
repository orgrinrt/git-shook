//! What the manual of git's hooks says of each event, as the tests hold the
//! declaration to it.
//!
//! Each entry is the event's name, whether a non-zero exit of the hook stops
//! what git runs it for, whether it carries the paths of what is staged, and
//! the stdin git feeds it, the word of a `Stdin` and empty where git feeds none.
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
//! An event carries paths where git runs it on the way to making a commit from
//! the index: `pre-commit`, `pre-merge-commit`, `prepare-commit-msg` and
//! `commit-msg`, and `pre-applypatch`, whose default hook runs `pre-commit`.
//!
//! Git feeds a hook on stdin at `pre-push`, `pre-receive`, `post-receive`,
//! `post-rewrite` and `reference-transaction`, a line a ref, and at
//! `proc-receive`, where it is the protocol both ways. Each of the six fixes
//! the word `pass`.

/// Name, whether it blocks, whether it carries paths, the stdin it fixes.
pub const EVENTS: [(&str, bool, bool, &str); 28] = [
    ("applypatch-msg", true, false, ""),
    ("pre-applypatch", true, true, ""),
    ("post-applypatch", false, false, ""),
    ("pre-commit", true, true, ""),
    ("pre-merge-commit", true, true, ""),
    ("prepare-commit-msg", true, true, ""),
    ("commit-msg", true, true, ""),
    ("post-commit", false, false, ""),
    ("pre-rebase", true, false, ""),
    ("post-checkout", false, false, ""),
    ("post-merge", false, false, ""),
    ("pre-push", true, false, "pass"),
    ("pre-receive", true, false, "pass"),
    ("update", true, false, ""),
    ("proc-receive", true, false, "pass"),
    ("post-receive", false, false, "pass"),
    ("post-update", false, false, ""),
    ("reference-transaction", true, false, "pass"),
    ("push-to-checkout", true, false, ""),
    ("pre-auto-gc", true, false, ""),
    ("post-rewrite", false, false, "pass"),
    ("sendemail-validate", true, false, ""),
    ("fsmonitor-watchman", false, false, ""),
    ("p4-changelist", true, false, ""),
    ("p4-prepare-changelist", true, false, ""),
    ("p4-post-changelist", false, false, ""),
    ("p4-pre-submit", true, false, ""),
    ("post-index-change", false, false, ""),
];
