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
use git_shook_declaration::declaration_text;
use notko::Maybe;
use renki_config::Walk;
use renki_manifest::Toml;
use shook_schema::Declaration;
use shook_schema_testing::parse_refusal;

/// The name of each event `d` walks, in the order it walks them.
fn walked<'a>(d: &Declaration<'a, Toml>) -> Vec<&'a str> {
    let mut walk = d.events();
    let mut names = Vec::new();
    while let Maybe::Is((name, _)) = walk.step() {
        names.push(name);
    }
    names
}

#[test]
fn the_committed_list_names_each_hook_once() {
    let names = documented();
    let mut once = names.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), names.len(), "the list names each hook once");
    assert_eq!(names.len(), 28);
}

#[test]
fn the_events_declared_are_the_hooks_git_documents() {
    git(|d| assert_eq!(walked(d), documented()));
}

#[test]
fn every_hook_git_documents_is_declared() {
    git(|d| {
        for name in documented() {
            assert!(d.event(name).is(), "{name} reads as an event");
        }
    });
}

#[test]
fn no_event_is_declared_that_git_does_not_document() {
    let names = documented();
    git(|d| {
        for name in walked(d) {
            assert!(names.contains(&name), "{name} is documented");
        }
        assert!(d.event("pre-comit").isnt());
        assert!(d.event("Pre-Commit").isnt());
        assert!(d.event("claude.Stop").isnt());
    });
}

#[test]
fn the_table_the_tests_hold_the_declaration_to_names_the_documented_hooks() {
    let held: Vec<&str> = EVENTS.iter().map(|(name, ..)| *name).collect();
    assert_eq!(held, documented());
}

#[test]
fn an_event_table_written_twice_is_refused_by_the_parse() {
    let twice = format!("{}\n[events.pre-push]\nblocks = true\n", declaration_text());
    let words = parse_refusal(&twice).expect("a table written twice does not parse");
    assert!(words.contains("not a document, at line"), "{words}");
}

#[test]
fn the_declaration_as_shipped_parses() {
    assert_eq!(parse_refusal(declaration_text()), None);
}
