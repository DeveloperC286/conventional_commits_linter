use super::*;

static NO_SPACE_AFTER_TYPE_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"{}($|[^ ])",
        *IGNORE_TYPE_AND_SCOPE_LINTING_ERRORS,
    ))
    .unwrap()
});

pub(crate) fn lint(commit_message: &str) -> Result<(), LintingError> {
    match NO_SPACE_AFTER_TYPE_REGEX.is_match(commit_message) {
        true => Err(LintingError::NoSpaceAfterColonPrecedingTypeAndScope),
        false => Ok(()),
    }
}
