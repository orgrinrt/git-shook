//! What this front says of a row beyond the base keys: it declares none, so a
//! row holds the base keys and nothing else. No event lets a row run detached,
//! since git waits on every hook, and the declaration names no default for a
//! miss.

#[path = "common/checked.rs"]
mod checked;
#[path = "common/documented.rs"]
mod documented;
#[path = "common/git.rs"]
mod git;

use checked::{checked, row_on};
use documented::documented;
use git::git;
use git_shook_declaration::declaration_text;
use notko::Maybe;
use renki_config::Walk;
use shook_schema_testing::refusal;

#[test]
fn the_front_declares_no_row_key_of_its_own() {
    git(|d| {
        assert_eq!(d.row_keys().count(), 0);
        for key in ["matcher", "if", "answers", "colour", "run"] {
            assert!(d.row_key(key).isnt(), "{key}");
        }
    });
}

#[test]
fn a_row_with_a_key_beyond_the_base_keys_is_refused_where_the_base_keys_pass() {
    let base = "paths = [\"*.sh\"]\nstdin = \"none\"\nmiss = \"allow\"\nbudget = 5\n";
    assert_eq!(checked(&row_on("pre-commit", base)), None);
    for line in [
        "colour = \"red\"\n",
        "matcher = \"Bash\"\n",
        "if = \"Bash(git *)\"\n",
        "answers = true\n",
        "Run = [\"a\"]\n",
    ] {
        let text = row_on("pre-commit", &format!("{base}{line}"));
        let (at, fault) = checked(&text).expect("refused");
        let key = line.split(' ').next().unwrap();
        assert_eq!(at, format!("git.pre-commit.0.{key}"), "{line}");
        assert_eq!(fault, "UnknownKey", "{line}");
    }
}

#[test]
fn a_row_with_a_key_beyond_the_base_keys_is_refused_on_every_event() {
    for name in documented() {
        let (at, fault) = checked(&row_on(name, "colour = \"red\"\n")).expect("refused");
        assert_eq!(at, format!("git.{name}.0.colour"), "{name}");
        assert_eq!(fault, "UnknownKey", "{name}");
    }
}

#[test]
fn no_event_lets_a_row_run_detached() {
    git(|d| {
        let mut walk = d.events();
        let mut seen = 0;
        while let Maybe::Is((name, event)) = walk.step() {
            assert!(!event.may_detach(), "{name}");
            seen += 1;
        }
        assert_eq!(seen, documented().len());
    });
}

#[test]
fn a_row_marked_async_is_refused_on_every_event_where_a_row_without_it_passes() {
    for name in documented() {
        assert_eq!(checked(&row_on(name, "")), None, "{name}");
        let (at, fault) = checked(&row_on(name, "async = true\n")).expect("refused");
        assert_eq!(at, format!("git.{name}.0.async"), "{name}");
        assert_eq!(fault, "RunsAttached", "{name}");
    }
}

#[test]
fn the_declaration_names_no_miss_for_an_event_and_a_schema_that_reads_one_refuses_it() {
    git(|d| assert!(d.event("pre-commit").is()));
    let at = "[events.pre-commit]\nblocks = true\n";
    assert!(declaration_text().contains(at));
    let named = declaration_text().replacen(at, &format!("{at}miss = \"refuse\"\n"), 1);
    let (key, words) = refusal(&named);
    assert_eq!(key, "events.pre-commit.miss");
    assert!(words.contains("no key of a front's declaration"), "{words}");
}
