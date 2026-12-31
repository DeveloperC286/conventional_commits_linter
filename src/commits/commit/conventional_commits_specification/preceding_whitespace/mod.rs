use super::*;

static PRECEDING_WHITESPACE_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("{PRECEDING_WHITESPACE}+")).unwrap());

pub(crate) fn lint(commit_message: &str) -> Result<(), LintingError> {
    match PRECEDING_WHITESPACE_REGEX.is_match(commit_message) {
        true => Err(LintingError::PrecedingWhitespace),
        false => Ok(()),
    }
}
