//! Which events block: where a non-zero exit of the hook stops what git runs it
//! for. A row may name a `miss` only on such an event.

#[path = "common/checked.rs"]
mod checked;
#[path = "common/events.rs"]
mod events;
#[path = "common/git.rs"]
mod git;

use checked::{checked, row_on};
use events::EVENTS;
use git::git;
use git_shook_declaration::declaration_text;
use notko::Maybe;
use shook_schema::Miss;
use shook_schema_testing::{first_row, read};

#[test]
fn each_event_blocks_where_the_manual_says_its_exit_stops_the_command() {
    git(|d| {
        for (name, blocks, ..) in EVENTS {
            assert_eq!(d.event(name).unwrap().blocks(), blocks, "{name}");
        }
    });
}

#[test]
fn a_miss_is_read_on_a_blocking_event_and_refused_on_one_that_blocks_nothing() {
    for (name, blocks, ..) in EVENTS {
        let outcome = checked(&row_on(name, "miss = \"allow\"\n"));
        if blocks {
            assert_eq!(outcome, None, "{name}");
        } else {
            let (at, fault) = outcome.expect("refused");
            assert_eq!(at, format!("git.{name}.0.miss"), "{name}");
            assert_eq!(fault, "NeverBlocks", "{name}");
        }
    }
}

#[test]
fn a_row_on_a_blocking_event_that_says_no_miss_refuses_and_elsewhere_has_none() {
    for (name, blocks, ..) in EVENTS {
        let text = row_on(name, "");
        let miss = first_row(declaration_text(), &text, name, |row, rule| {
            read(row.miss(rule))
        });
        let want = if blocks {
            Maybe::Is(Miss::Refuse)
        } else {
            Maybe::Isnt
        };
        assert_eq!(miss, want, "{name}");
    }
}
