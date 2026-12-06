//! What the script `git-shook` says of the events it knows and of the standard
//! input it gives each, read from the script's own text.

const SCRIPT: &str = include_str!("../../../../git-shook");

/// The events the script accepts: the words of its `KNOWN_EVENTS`.
pub fn known_events() -> Vec<&'static str> {
    let (_, after) = SCRIPT
        .split_once("KNOWN_EVENTS=\"")
        .expect("the script lists its known events");
    let (list, _) = after.split_once('"').expect("the list ends");
    list.split_whitespace().collect()
}

/// The arms of the case in the dispatcher that gives an entry its standard
/// input, each as the word of the `Stdin` it amounts to and the events it
/// names. An arm that reads the input once into a file for every entry to read
/// is `replay`; an arm that hands the stream itself over, `in=-`, is `pass`.
/// An event no arm names gets `/dev/null`, which is `none`.
pub fn stdin_arms() -> Vec<(&'static str, Vec<&'static str>)> {
    let (_, after) = SCRIPT
        .split_once("in=/dev/null\ncase \\$ev in\n")
        .expect("the dispatcher defaults the input and then picks by event");
    let (block, _) = after.split_once("esac").expect("the case ends");
    let mut arms: Vec<(Vec<&str>, String)> = Vec::new();
    for line in block.lines() {
        match line.split_once(')') {
            Some((names, rest)) => {
                let names = names.split('|').map(str::trim).collect();
                arms.push((names, rest.to_owned()));
            }
            None => {
                let (_, body) = arms.last_mut().expect("a line belongs to an arm");
                body.push_str(line);
            }
        }
    }
    arms.into_iter()
        .map(|(names, body)| {
            let word = if body.contains("cat >") {
                "replay"
            } else if body.contains("in=-") {
                "pass"
            } else {
                panic!("an arm the test cannot read: {names:?}")
            };
            (word, names)
        })
        .collect()
}

/// The word of the `Stdin` the script gives the entries of `event`.
pub fn stdin_of(event: &str) -> &'static str {
    stdin_arms()
        .into_iter()
        .find(|(_, names)| names.contains(&event))
        .map_or("none", |(word, _)| word)
}
