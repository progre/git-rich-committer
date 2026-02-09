use std::{borrow::Cow, fmt::Display, sync::LazyLock};

use regex::Regex;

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
    let c = AUTHOR_COMMITTER_RE.captures(line)?;
    let author_timestamp = c.get(1).unwrap().as_str();
    let author_name = c.get(2).unwrap().as_str();
    let committer_timestamp = c.get(3).unwrap().as_str();
    let committer_name = c.get(4).unwrap().as_str();
    Some((
        author_timestamp,
        author_name,
        committer_timestamp,
        committer_name,
    ))
}

pub fn remove_committer(line: &str) -> Cow<'_, str> {
    COMMITTER_CAP_ESC_RE.replace(line, "${1}")
}

pub fn replace_committer(
    line: &str,
    timestamp: Option<impl Display>,
    show_name: bool,
) -> Cow<'_, str> {
    let committer_name_capture = if show_name { "${3}" } else { "" };
    let rep = if let Some(timestamp) = timestamp {
        format!("${{1}}{timestamp}${{2}}{committer_name_capture}${{4}}")
    } else {
        format!("{committer_name_capture}${{4}}")
    };
    COMMITTER_CAP_TIMESTAMP_PRE_SUF_RE.replace(line, rep)
}
