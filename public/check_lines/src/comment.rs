#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Markers {
    pub lines: Vec<String>,
    pub blocks: Vec<(String, String)>,
}

impl Markers {
    pub(crate) fn new(lines: &[&str], blocks: &[(&str, &str)]) -> Self {
        Self {
            lines: lines.iter().map(|line| (*line).to_string()).collect(),
            blocks: blocks
                .iter()
                .map(|(open, close)| ((*open).to_string(), (*close).to_string()))
                .collect(),
        }
    }

    pub(crate) fn markdown() -> Self {
        Self::new(&[], &[("<!--", "-->")])
    }
}

pub(crate) fn is_markdown(path: &str) -> bool {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    name.rsplit_once('.').is_some_and(|(_, extension)| {
        extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("markdown")
    })
}
