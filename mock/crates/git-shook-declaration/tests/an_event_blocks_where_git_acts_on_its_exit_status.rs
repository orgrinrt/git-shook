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
fn eighteen_of_the_twenty_eight_events_block() {
    git(|d| {
        let blocking = EVENTS
            .iter()
            .filter(|(name, ..)| d.event(name).unwrap().blocks())
            .count();
        assert_eq!(blocking, 18);
    });
}

#[test]
fn the_events_after_which_git_has_done_its_work_do_not_block() {
    git(|d| {
        for name in [
            "post-applypatch",
            "post-commit",
            "post-checkout",
            "post-merge",
            "post-receive",
            "post-update",
            "post-rewrite",
            "post-index-change",
            "p4-post-changelist",
        ] {
            assert!(!d.event(name).unwrap().blocks(), "{name}");
        }
    });
}

#[test]
fn a_hook_that_fails_open_by_git_s_own_rule_does_not_block() {
    git(|d| assert!(!d.event("fsmonitor-watchman").unwrap().blocks()));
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
