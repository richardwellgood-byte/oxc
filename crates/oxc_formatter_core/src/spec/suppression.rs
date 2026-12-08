/// Returns `true` if a comment body is a suppression marker.
/// `body` should be the comment text *without* its `//` or `/* */` framing.
pub fn is_suppression_marker(body: &str) -> bool {
    matches!(body.trim(), "oxfmt-ignore" | "prettier-ignore")
}

/// Returns `true` if a comment, its `//` or `/* */` framing included, is a suppression marker.
pub fn is_suppression_comment(comment: &str) -> bool {
    let body = comment
        .strip_circumfix("/*", "*/")
        .or_else(|| comment.strip_prefix("//"))
        .unwrap_or(comment);
    is_suppression_marker(body)
}
