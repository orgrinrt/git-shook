//! Which events fix a stdin: the ones git feeds a hook on, each as `pass`. A row
//! may set its own `stdin` only on an event that fixes none.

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
fn each_event_fixes_the_stdin_git_feeds_it() {
    git(|d| {
        for (name, _, _, stdin) in EVENTS {
            let fixed = match d.event(name).unwrap().stdin() {
                Maybe::Is(stdin) => stdin.word(),
                Maybe::Isnt => "",
            };
            assert_eq!(fixed, stdin, "{name}");
        }
    });
}

#[test]
fn six_events_fix_a_stdin_and_each_fixes_pass() {
    git(|d| {
        let fixing: Vec<(&str, Stdin)> = EVENTS
            .iter()
            .filter_map(|(name, ..)| match d.event(name).unwrap().stdin() {
                Maybe::Is(stdin) => Some((*name, stdin)),
                Maybe::Isnt => None,
            })
            .collect();
        assert_eq!(
            fixing,
            [
                ("pre-push", Stdin::Pass),
                ("pre-receive", Stdin::Pass),
                ("proc-receive", Stdin::Pass),
                ("post-receive", Stdin::Pass),
                ("reference-transaction", Stdin::Pass),
                ("post-rewrite", Stdin::Pass),
            ]
        );
    });
}

#[test]
fn a_row_setting_stdin_on_pre_push_is_refused_where_the_same_row_on_pre_commit_passes() {
    assert_eq!(checked(&row_on("pre-commit", "stdin = \"none\"\n")), None);
    let (at, fault) = checked(&row_on("pre-push", "stdin = \"none\"\n")).expect("refused");
    assert_eq!(at, "git.pre-push.0.stdin");
    assert_eq!(fault, "StdinFixed");
}

#[test]
fn a_row_may_set_any_word_where_git_feeds_nothing_and_none_where_it_does() {
    for (name, _, _, fixed) in EVENTS {
        for word in Stdin::ALL.map(Stdin::word) {
            let outcome = checked(&row_on(name, &format!("stdin = \"{word}\"\n")));
            if fixed.is_empty() {
                assert_eq!(outcome, None, "{name} {word}");
            } else {
                let (at, fault) = outcome.expect("refused");
                assert_eq!(at, format!("git.{name}.0.stdin"), "{name} {word}");
                assert_eq!(fault, "StdinFixed", "{name} {word}");
            }
        }
    }
}
