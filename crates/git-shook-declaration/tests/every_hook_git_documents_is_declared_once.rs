//! The events the declaration holds are the hook names git documents, each
//! once and no others, in the order the committed list holds them.

#[path = "common/documented.rs"]
mod documented;
#[path = "common/events.rs"]
mod events;
#[path = "common/git.rs"]
mod git;

use documented::documented;
use events::EVENTS;
use git::git;
use notko::Maybe;
use renki_config::Walk;

#[test]
fn the_committed_list_names_each_hook_once() {
    let names = documented();
    let mut once = names.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), names.len(), "the list names each hook once");
}

#[test]
fn the_events_declared_are_the_hooks_git_documents() {
    git(|d| {
        let mut declared = Vec::new();
        let mut walk = d.events();
        while let Maybe::Is((name, _)) = walk.step() {
            declared.push(name);
        }
        assert_eq!(declared, documented());
    });
}

#[test]
fn the_table_the_tests_hold_the_declaration_to_names_the_documented_hooks() {
    let held: Vec<&str> = EVENTS.iter().map(|(name, ..)| *name).collect();
    assert_eq!(held, documented());
}
