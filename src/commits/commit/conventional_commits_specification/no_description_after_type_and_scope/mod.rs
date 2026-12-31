use super::*;

static NO_DESCRIPTION_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"{}([[:space:]]*($|\n))",
        *IGNORE_TYPE_AND_SCOPE_LINTING_ERRORS,
    ))
    .unwrap()
});

pub(crate) fn lint(commit_message: &str) -> Result<(), LintingError> {
    match NO_DESCRIPTION_REGEX.is_match(commit_message) {
        true => Err(LintingError::NoDescriptionAfterTypeAndScope),
        false => Ok(()),
    }
}
