use super::*;

static EXCLAMATION_MARK_BEFORE_SCOPE_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        "{OPTIONAL_PRECEDING_WHITESPACE}{TYPE}(!){EMPTY_SCOPE_OR_SCOPE}:",
    ))
    .unwrap()
});

pub(crate) fn lint(commit_message: &str) -> Result<(), LintingError> {
    match EXCLAMATION_MARK_BEFORE_SCOPE_REGEX.is_match(commit_message) {
        true => Err(LintingError::ExclamationMarkBeforeScope),
        false => Ok(()),
    }
}
