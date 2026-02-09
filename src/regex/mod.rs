#[cfg(feature = "regex")]
#[allow(clippy::module_inception)]
mod regex;
#[cfg(feature = "regress")]
mod regress;

#[cfg(feature = "regex")]
pub use regex::{extract_author_and_committer, remove_committer, replace_committer};
#[cfg(feature = "regress")]
pub use regress::{extract_author_and_committer, remove_committer, replace_committer};

use const_format::formatcp;

const ESC_PAT: &str = r"\x1b\[[^m]*?m";
const TIMESTAMP_PAT: &str = r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}";
const NAME_PAT: &str = r"[^>]+?";
// ` \e[...m(yyyy-MM-ddThh:mm) \e[...m<NAME>`
const AUTHOR_TIMESTAMP_NAME_PAT: &str =
    formatcp!(r" {ESC_PAT}\(({TIMESTAMP_PAT})\) {ESC_PAT}<({NAME_PAT})>");
const COMMITTER_TIMESTAMP_NAME_PAT: &str =
    formatcp!(r"{ESC_PAT} \(({TIMESTAMP_PAT})\) {ESC_PAT}<({NAME_PAT})>");

static AUTHOR_COMMITTER_PAT: &str =
    formatcp!(r"{AUTHOR_TIMESTAMP_NAME_PAT}{COMMITTER_TIMESTAMP_NAME_PAT}{ESC_PAT}$");
static COMMITTER_CAP_ESC_PAT: &str =
    formatcp!(r"{ESC_PAT} \({TIMESTAMP_PAT}\) {ESC_PAT}<{NAME_PAT}>({ESC_PAT})$");
static COMMITTER_CAP_TIMESTAMP_PRE_SUF_PAT: &str =
    formatcp!(r"( \(){TIMESTAMP_PAT}(\))( {ESC_PAT}<{NAME_PAT}>)({ESC_PAT})$");
