use std::{borrow::Cow, fmt::Display, sync::LazyLock};

use regress::Regex;

use crate::regex::{
    AUTHOR_COMMITTER_PAT, COMMITTER_CAP_ESC_PAT, COMMITTER_CAP_TIMESTAMP_PRE_SUF_PAT,
};

static AUTHOR_COMMITTER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(AUTHOR_COMMITTER_PAT).unwrap());
static COMMITTER_CAP_ESC_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(COMMITTER_CAP_ESC_PAT).unwrap());
static COMMITTER_CAP_TIMESTAMP_PRE_SUF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(COMMITTER_CAP_TIMESTAMP_PRE_SUF_PAT).unwrap());

pub fn extract_author_and_committer(line: &str) -> Option<(&str, &str, &str, &str)> {
    let c = AUTHOR_COMMITTER_RE.find(line)?;
    let range = c.group(1).unwrap();
    let author_timestamp = &line[range];
    let range = c.group(2).unwrap();
    let author_name = &line[range];
    let range = c.group(3).unwrap();
    let committer_timestamp = &line[range];
    let range = c.group(4).unwrap();
    let committer_name = &line[range];
    Some((
        author_timestamp,
        author_name,
        committer_timestamp,
        committer_name,
    ))
}

pub fn remove_committer(line: &str) -> String {
    COMMITTER_CAP_ESC_RE.replace(line, "$1")
}

pub fn replace_committer<'a>(
    line: &'a str,
    timestamp: Option<impl Display>,
    show_name: bool,
) -> Cow<'a, str> {
    Cow::Owned(COMMITTER_CAP_TIMESTAMP_PRE_SUF_RE.replace_with(line, |m| {
        let timestamp_close = &line[m.group(2).unwrap()];
        let name = if show_name {
            &line[m.group(3).unwrap()]
        } else {
            ""
        };
        let end = &line[m.group(4).unwrap()];
        if let Some(timestamp) = timestamp {
            let timestamp_open = &line[m.group(1).unwrap()];
            format!("{timestamp_open}{timestamp}{timestamp_close}{name}{end}")
        } else {
            format!("{name}{end}")
        }
    }))
}
