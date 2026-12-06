//! Which events carry paths, so a row on them may name `paths`: the ones git
//! runs on the way to making a commit from the index. `pre-push` is not one.

#[path = "common/checked.rs"]
mod checked;
#[path = "common/events.rs"]
mod events;
#[path = "common/git.rs"]
mod git;

use checked::{checked, row_on};
use events::EVENTS;
use git::git;

const GLOBS: &str = "paths = [\"*.sh\", \"src/**\"]\n";

#[test]
fn each_event_carries_paths_where_a_commit_is_made_from_the_index() {
    git(|d| {
        for (name, _, paths, _) in EVENTS {
            assert_eq!(d.event(name).unwrap().paths(), paths, "{name}");
        }
    });
}

#[test]
fn five_events_carry_paths() {
    git(|d| {
        let carrying: Vec<&str> = EVENTS
            .iter()
            .map(|(name, ..)| *name)
            .filter(|name| d.event(name).unwrap().paths())
            .collect();
        assert_eq!(
            carrying,
            [
                "pre-applypatch",
                "pre-commit",
                "pre-merge-commit",
                "prepare-commit-msg",
                "commit-msg"
            ]
        );
    });
}

#[test]
fn a_row_with_paths_on_pre_push_is_refused_where_the_same_row_on_pre_commit_passes() {
    assert_eq!(checked(&row_on("pre-commit", GLOBS)), None);
    let (at, fault) = checked(&row_on("pre-push", GLOBS)).expect("refused");
    assert_eq!(at, "git.pre-push.0.paths");
    assert_eq!(fault, "PathsUntouched");
}

#[test]
fn a_row_with_paths_passes_on_an_event_that_carries_them_and_is_refused_elsewhere() {
    for (name, _, paths, _) in EVENTS {
        let outcome = checked(&row_on(name, GLOBS));
        if paths {
            assert_eq!(outcome, None, "{name}");
        } else {
            let (at, fault) = outcome.expect("refused");
            assert_eq!(at, format!("git.{name}.0.paths"), "{name}");
            assert_eq!(fault, "PathsUntouched", "{name}");
        }
    }
}
