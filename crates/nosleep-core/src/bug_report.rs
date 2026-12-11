//! Bug report form. There is no network call and no token: the app builds a
//! pre-filled `issues/new` link and the user submits it on GitHub in their own session.
//! (The Flutter version shipped a write token inside the app; nothing secret can live
//! in a client binary.) Synchronous and infallible-to-submit, so no controller.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BugLabel {
    #[default]
    Bug,
    Enhancement,
    Documentation,
}

impl BugLabel {
    pub const ALL: [BugLabel; 3] = [
        BugLabel::Bug,
        BugLabel::Enhancement,
        BugLabel::Documentation,
    ];
    /// GitHub label name.
    pub fn name(self) -> &'static str {
        match self {
            BugLabel::Bug => "bug",
            BugLabel::Enhancement => "enhancement",
            BugLabel::Documentation => "documentation",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BugReportDraft {
    pub title: String,
    pub description: String,
    pub label: BugLabel,
}

/// A rejected value, as a typed error; the view localizes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BugReportError {
    TitleEmpty,
    TitleTooShort,
    TitleTooLong,
    DescriptionEmpty,
    /// The configured `owner/name` does not make a valid URL (a build-time mistake).
    RepoInvalid,
}

/// Which form field an error belongs to, so a view needs no list of variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BugField {
    Title,
    Description,
    /// Not a field the user fills in (a build-time mistake).
    Form,
}

impl BugReportError {
    pub fn field(self) -> BugField {
        match self {
            BugReportError::TitleEmpty
            | BugReportError::TitleTooShort
            | BugReportError::TitleTooLong => BugField::Title,
            BugReportError::DescriptionEmpty => BugField::Description,
            BugReportError::RepoInvalid => BugField::Form,
        }
    }
}

pub const TITLE_MIN: usize = 5;
pub const TITLE_MAX: usize = 120;

/// All problems at once, so the form can mark every field.
pub fn validate(d: &BugReportDraft) -> Vec<BugReportError> {
    let mut errs = Vec::new();
    let n = d.title.trim().chars().count();
    if n == 0 {
        errs.push(BugReportError::TitleEmpty);
    } else if n < TITLE_MIN {
        errs.push(BugReportError::TitleTooShort);
    } else if n > TITLE_MAX {
        errs.push(BugReportError::TitleTooLong);
    }
    if d.description.trim().is_empty() {
        errs.push(BugReportError::DescriptionEmpty);
    }
    errs
}

/// `repo` is `owner/name`; `app_info` e.g. `NoSleep 0.1.0 (web)`.
pub fn issue_url(
    repo: &str,
    d: &BugReportDraft,
    app_info: &str,
) -> Result<url::Url, Vec<BugReportError>> {
    let errs = validate(d);
    if !errs.is_empty() {
        return Err(errs);
    }
    let body = format!("{}\n\n---\n{app_info}", d.description.trim());
    let mut url = url::Url::parse(&format!("https://github.com/{repo}/issues/new"))
        .map_err(|_| vec![BugReportError::RepoInvalid])?;
    url.query_pairs_mut()
        .append_pair("title", d.title.trim())
        .append_pair("body", &body)
        .append_pair("labels", d.label.name());
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(t: &str, d: &str) -> BugReportDraft {
        BugReportDraft {
            title: t.into(),
            description: d.into(),
            label: BugLabel::Enhancement,
        }
    }

    #[test]
    fn validation_reports_every_problem() {
        assert_eq!(
            validate(&draft("", "")),
            [BugReportError::TitleEmpty, BugReportError::DescriptionEmpty]
        );
        assert_eq!(
            validate(&draft("abc", "x")),
            [BugReportError::TitleTooShort]
        );
        assert_eq!(
            validate(&draft(&"x".repeat(121), "x")),
            [BugReportError::TitleTooLong]
        );
        assert!(validate(&draft("A real title", "details")).is_empty());
    }

    #[test]
    fn url_is_encoded_and_labelled() {
        let u = issue_url("o/r", &draft("Crash & burn", "line1\nline2"), "NoSleep 0.1").unwrap();
        assert_eq!(u.host_str(), Some("github.com"));
        let q: std::collections::HashMap<_, _> = u.query_pairs().into_owned().collect();
        assert_eq!(q["title"], "Crash & burn");
        assert_eq!(q["labels"], "enhancement");
        assert!(q["body"].starts_with("line1\nline2"));
        assert!(q["body"].ends_with("NoSleep 0.1"));
        assert!(
            !u.as_str().contains("Crash & burn"),
            "ampersand must be percent-encoded"
        );
    }

    #[test]
    fn invalid_draft_gives_no_url() {
        assert!(issue_url("o/r", &draft("", ""), "x").is_err());
    }
}
