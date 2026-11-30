use crate::comment::{self, Markers};
use crate::config::ListCount;
use crate::report::{Issue, IssueKind};

use list::{ListRun, flush, list_content};

mod list;

const MAX_HEADING_INDENT: usize = 3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Limits {
    pub title: usize,
    pub list: usize,
    pub ordered: ListCount,
    pub unordered: ListCount,
}

/// Checks heading and list item widths in markdown and doc comments.
///
/// Markdown files are read as markdown directly. Other files contribute only
/// their leading comment lines, using the configured markers, so a doc comment
/// that contains markdown headings or lists gets the same width checks. Fenced
/// code blocks are skipped because their contents are examples, not prose.
/// Consecutive list items of the same kind also form one list whose item count
/// must stay inside its configured range, while nested items are not counted.
pub(crate) fn issues(content: &str, path: &str, markers: &Markers, limits: Limits) -> Vec<Issue> {
    let lines = if comment::is_markdown(path) {
        markdown_lines(content)
    } else {
        comment_lines(content, markers)
    };
    let mut issues = Vec::new();
    let mut fence: Option<Fence> = None;
    let mut run: Option<ListRun> = None;
    for (number, text) in lines {
        let indent = leading_indent(&text);
        let text = text.trim_start();
        if indent <= MAX_HEADING_INDENT
            && let Some(marker) = Fence::parse(text)
        {
            flush(&mut issues, &mut run, limits);
            match fence {
                Some(active) if active.closes(marker) => fence = None,
                None => fence = Some(marker),
                Some(_) => {}
            }
            continue;
        }
        if fence.is_some() {
            flush(&mut issues, &mut run, limits);
            continue;
        }
        if text.is_empty() {
            continue;
        }
        if indent <= MAX_HEADING_INDENT
            && let Some(heading) = heading_content(text)
        {
            flush(&mut issues, &mut run, limits);
            let width = heading.chars().count();
            if width > limits.title {
                issues.push(issue(number, IssueKind::Title, width, limits.title));
            }
            continue;
        }
        if let Some(item) = list_content(text) {
            let width = item.content.trim_end().chars().count();
            if width > limits.list {
                issues.push(issue(number, IssueKind::List, width, limits.list));
            }
            match run.take() {
                Some(active) if indent > active.indent => run = Some(active),
                Some(active) if indent == active.indent && item.kind == active.kind => {
                    run = Some(ListRun {
                        count: active.count + 1,
                        ..active
                    });
                }
                Some(active) => {
                    flush(&mut issues, &mut Some(active), limits);
                    run = Some(ListRun::new(item.kind, indent, number));
                }
                None => run = Some(ListRun::new(item.kind, indent, number)),
            }
            continue;
        }
        match run {
            Some(active) if indent > active.indent => {}
            _ => flush(&mut issues, &mut run, limits),
        }
    }
    flush(&mut issues, &mut run, limits);
    issues
}

fn issue(line: u32, kind: IssueKind, actual: usize, limit: usize) -> Issue {
    Issue {
        line: Some(line),
        kind,
        actual: actual as u32,
        limit: limit as u32,
    }
}

fn markdown_lines(content: &str) -> Vec<(u32, String)> {
    content
        .lines()
        .enumerate()
        .map(|(index, line)| (index as u32 + 1, line.to_string()))
        .collect()
}

fn comment_lines(content: &str, markers: &Markers) -> Vec<(u32, String)> {
    let mut lines = Vec::new();
    let mut block: Option<&str> = None;
    for (index, raw) in content.lines().enumerate() {
        let number = index as u32 + 1;
        if let Some(end) = block {
            let trimmed = raw.trim_start();
            match trimmed.find(end) {
                Some(position) => {
                    let body = continuation_body(&trimmed[..position], end);
                    lines.push((number, body.to_string()));
                    block = None;
                }
                None => lines.push((number, continuation_body(raw, end).to_string())),
            }
            continue;
        }
        let trimmed = raw.trim_start();
        if let Some((open, end)) = markers
            .blocks
            .iter()
            .find(|(open, _)| trimmed.starts_with(open.as_str()))
            .map(|(open, end)| (open.as_str(), end.as_str()))
            && let Some(rest) = strip_block_open(trimmed, open)
        {
            match rest.find(end) {
                Some(position) => lines.push((number, opening_body(&rest[..position]).to_string())),
                None => {
                    lines.push((number, opening_body(rest).to_string()));
                    block = Some(end);
                }
            }
            continue;
        }
        if let Some(marker) = markers
            .lines
            .iter()
            .find(|marker| trimmed.starts_with(marker.as_str()))
            .map(String::as_str)
            && let Some(rest) = trimmed.strip_prefix(marker)
        {
            lines.push((number, line_body(rest, marker).to_string()));
        }
    }
    lines
}

fn strip_block_open<'a>(text: &'a str, open: &str) -> Option<&'a str> {
    if open == "/*" {
        for prefix in ["/*!", "/**", "/*"] {
            if let Some(rest) = text.strip_prefix(prefix) {
                return Some(rest);
            }
        }
        None
    } else {
        text.strip_prefix(open)
    }
}

fn line_body<'a>(rest: &'a str, marker: &str) -> &'a str {
    let rest = if marker == "//" {
        rest.strip_prefix('!')
            .or_else(|| rest.strip_prefix('/'))
            .unwrap_or(rest)
    } else {
        rest
    };
    strip_optional_space(rest)
}

fn opening_body(text: &str) -> &str {
    strip_optional_space(text)
}

fn continuation_body<'a>(raw: &'a str, end: &str) -> &'a str {
    let trimmed = raw.trim_start();
    if end != "*/" || trimmed.len() == raw.len() {
        return strip_optional_space(trimmed);
    }
    let trimmed = trimmed.strip_prefix('*').unwrap_or(trimmed);
    strip_optional_space(trimmed)
}

fn strip_optional_space(text: &str) -> &str {
    text.strip_prefix(' ')
        .or_else(|| text.strip_prefix('\t'))
        .unwrap_or(text)
}

fn leading_indent(line: &str) -> usize {
    line.chars()
        .take_while(|character| *character == ' ' || *character == '\t')
        .map(|character| if character == '\t' { 4 } else { 1 })
        .sum()
}

fn heading_content(text: &str) -> Option<&str> {
    let hashes = text.bytes().take_while(|byte| *byte == b'#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &text[hashes..];
    if !rest.is_empty() && !rest.starts_with([' ', '\t']) {
        return None;
    }
    Some(strip_closing_hashes(rest.trim_start()))
}

fn strip_closing_hashes(text: &str) -> &str {
    let trimmed = text.trim_end();
    let hashes = trimmed
        .bytes()
        .rev()
        .take_while(|byte| *byte == b'#')
        .count();
    if hashes == 0 {
        return trimmed;
    }
    let before = &trimmed[..trimmed.len() - hashes];
    if before.is_empty() || before.ends_with([' ', '\t']) {
        before.trim_end()
    } else {
        trimmed
    }
}

#[derive(Clone, Copy)]
struct Fence {
    character: u8,
    length: usize,
}

impl Fence {
    fn parse(text: &str) -> Option<Self> {
        let character = *text.as_bytes().first()?;
        if character != b'`' && character != b'~' {
            return None;
        }
        let length = text.bytes().take_while(|byte| *byte == character).count();
        (length >= 3).then_some(Self { character, length })
    }

    fn closes(self, other: Self) -> bool {
        self.character == other.character && other.length >= self.length
    }
}
