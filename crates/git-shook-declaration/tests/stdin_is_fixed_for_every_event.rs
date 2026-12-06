//! Every event fixes the stdin of its rows, so no row sets its own: `replay` where
//! git feeds a line a ref, `pass` where it is a protocol, `none` where git feeds
//! nothing.

#[path = "common/checked.rs"]
mod checked;
#[path = "common/events.rs"]
mod events;
#[path = "common/git.rs"]
mod git;

use checked::{checked, row_on};
use events::EVENTS;
use git::git;
use notko::Maybe;
use shook_schema::Stdin;

#[test]
fn each_event_fixes_the_stdin_the_manual_says_git_feeds_it() {
    git(|d| {
        for (name, _, _, stdin) in EVENTS {
            let fixed = match d.event(name).unwrap().stdin() {
                Maybe::Is(stdin) => stdin.word(),
                Maybe::Isnt => "open",
            };
            assert_eq!(fixed, stdin, "{name}");
        }
    });
}

#[test]
fn a_row_setting_stdin_on_pre_push_is_refused_where_the_same_row_without_it_passes() {
    assert_eq!(checked(&row_on("pre-push", "")), None);
    let (at, fault) = checked(&row_on("pre-push", "stdin = \"none\"\n")).expect("refused");
    assert_eq!(at, "git.pre-push.0.stdin");
    assert_eq!(fault, "StdinFixed");
}

#[test]
fn a_row_setting_any_stdin_word_is_refused_on_every_event() {
    for (name, ..) in EVENTS {
        assert_eq!(checked(&row_on(name, "")), None, "{name}");
        for word in Stdin::ALL.map(Stdin::word) {
            let (at, fault) =
                checked(&row_on(name, &format!("stdin = \"{word}\"\n"))).expect("refused");
            assert_eq!(at, format!("git.{name}.0.stdin"), "{name} {word}");
            assert_eq!(fault, "StdinFixed", "{name} {word}");
        }
    }
}
