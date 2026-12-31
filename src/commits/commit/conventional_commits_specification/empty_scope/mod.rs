use super::*;

static EMPTY_SCOPE_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        "{OPTIONAL_PRECEDING_WHITESPACE}{TYPE}{OPTIONAL_EXCLAMATION}{EMPTY_SCOPE}{OPTIONAL_EXCLAMATION}:",
    ))
    .unwrap()
});

pub(crate) fn lint(commit_message: &str) -> Result<(), LintingError> {
    match EMPTY_SCOPE_REGEX.is_match(commit_message) {
        true => Err(LintingError::EmptyScope),
        false => Ok(()),
    }
}
