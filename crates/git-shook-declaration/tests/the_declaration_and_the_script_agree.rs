//! The declaration holds the events the script accepts and fixes, for each, the
//! standard input the script gives its entries.

#[path = "common/git.rs"]
mod git;
#[path = "common/script.rs"]
mod script;

use git::git;
use notko::Maybe;
use renki_config::Walk;
use script::{known_events, stdin_arms, stdin_of};

#[test]
fn the_events_declared_are_the_events_the_script_accepts() {
    git(|d| {
        let mut declared = Vec::new();
        let mut walk = d.events();
        while let Maybe::Is((name, _)) = walk.step() {
            declared.push(name);
        }
        let mut known = known_events();
        assert!(
            known.len() > 20,
            "{} events read from the script",
            known.len()
        );
        declared.sort_unstable();
        known.sort_unstable();
        assert_eq!(declared, known);
    });
}

#[test]
fn each_event_fixes_the_stdin_the_script_gives_its_entries() {
    git(|d| {
        for name in known_events() {
            let fixed = match d.event(name).unwrap().stdin() {
                Maybe::Is(stdin) => stdin.word(),
                Maybe::Isnt => "open",
            };
            assert_eq!(fixed, stdin_of(name), "{name}");
        }
    });
}

#[test]
fn the_events_the_script_feeds_are_events_it_accepts() {
    let known = known_events();
    let arms = stdin_arms();
    assert!(!arms.is_empty(), "the script's input arms are read");
    for (_, names) in arms {
        for name in names {
            assert!(known.contains(&name), "{name}");
        }
    }
}
