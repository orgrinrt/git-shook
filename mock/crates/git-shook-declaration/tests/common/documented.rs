//! The hook names git documents, from the committed list.

/// The hook names git documents, as the committed list holds them: the lines
/// of the list that are no comment and not empty, in its order.
pub fn documented() -> Vec<&'static str> {
    include_str!("../git-hooks.list")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}
