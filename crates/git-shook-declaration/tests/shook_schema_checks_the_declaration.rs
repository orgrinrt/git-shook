//! The declaration reads, a row on each event it declares passes `check`, and a
//! row on an event git has not is refused by name.

#[path = "common/checked.rs"]
mod checked;
#[path = "common/documented.rs"]
mod documented;
#[path = "common/git.rs"]
mod git;

use checked::{checked, row_on};
use documented::documented;
use git::git;
use notko::Maybe;
use renki_config::Walk;

#[test]
fn the_front_is_git_and_its_one_door_is_the_hooks_directory() {
    git(|d| {
        assert_eq!(d.front(), "git");
        let mut doors = d.doors();
        assert_eq!(doors.step(), Maybe::Is("hook"));
        assert_eq!(doors.step(), Maybe::Isnt);
    });
}

#[test]
fn every_event_comes_through_the_one_door() {
    git(|d| {
        let mut events = d.events();
        let mut seen = 0;
        while let Maybe::Is((name, event)) = events.step() {
            let mut doors = event.doors();
            assert_eq!(doors.step(), Maybe::Is("hook"), "{name}");
            assert_eq!(doors.step(), Maybe::Isnt, "{name}");
            seen += 1;
        }
        assert_eq!(seen, documented().len());
    });
}

#[test]
fn a_row_on_every_event_git_documents_passes_check() {
    for name in documented() {
        assert_eq!(checked(&row_on(name, "")), None, "{name}");
    }
}

#[test]
fn a_row_on_an_event_git_has_not_is_refused_where_the_same_row_on_one_it_has_passes() {
    assert_eq!(checked(&row_on("pre-commit", "")), None);
    for event in [
        "pre-comit",
        "Pre-Commit",
        "post-commits",
        "PreToolUse",
        "pre",
    ] {
        let (at, fault) = checked(&row_on(event, "")).expect("refused");
        assert_eq!(fault, "UnknownEvent", "{event}");
        assert!(at.starts_with(&format!("git.{event}")), "{event}: {at}");
    }
}
