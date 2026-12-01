use crate::config::ListCount;
use crate::report::{Issue, IssueKind};

use super::{Limits, issue};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ListKind {
    Ordered,
    Unordered,
}

impl ListKind {
    fn issue(self) -> IssueKind {
        match self {
            Self::Ordered => IssueKind::OrderedListCount,
            Self::Unordered => IssueKind::UnorderedListCount,
        }
    }

    fn limits(self, limits: Limits) -> ListCount {
        match self {
            Self::Ordered => limits.ordered,
            Self::Unordered => limits.unordered,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct ListRun {
    pub(super) kind: ListKind,
    pub(super) indent: usize,
    pub(super) start: u32,
    pub(super) count: usize,
}

impl ListRun {
    pub(super) fn new(kind: ListKind, indent: usize, start: u32) -> Self {
        Self {
            kind,
            indent,
            start,
            count: 1,
        }
    }
}

pub(super) fn flush(issues: &mut Vec<Issue>, run: &mut Option<ListRun>, limits: Limits) {
    let Some(active) = run.take() else {
        return;
    };
    let limit = active.kind.limits(limits);
    if !limit.enabled {
        return;
    }
    if active.count < limit.min {
        issues.push(issue(
            active.start,
            active.kind.issue(),
            active.count,
            limit.min,
        ));
    } else if active.count > limit.max {
        issues.push(issue(
            active.start,
            active.kind.issue(),
            active.count,
            limit.max,
        ));
    }
}

pub(super) struct ListItem<'a> {
    pub(super) kind: ListKind,
    pub(super) content: &'a str,
}

pub(super) fn list_content(text: &str) -> Option<ListItem<'_>> {
    let bytes = text.as_bytes();
    match bytes.first()? {
        b'-' | b'*' | b'+' => {
            if !bytes.get(1).is_some_and(u8::is_ascii_whitespace) {
                return None;
            }
            Some(ListItem {
                kind: ListKind::Unordered,
                content: text[1..].trim_start(),
            })
        }
        b'0'..=b'9' => {
            let digits = bytes
                .iter()
                .take_while(|byte| byte.is_ascii_digit())
                .count();
            let marker = *bytes.get(digits)?;
            if (marker == b'.' || marker == b')')
                && bytes.get(digits + 1).is_some_and(u8::is_ascii_whitespace)
            {
                Some(ListItem {
                    kind: ListKind::Ordered,
                    content: text[digits + 1..].trim_start(),
                })
            } else {
                None
            }
        }
        _ => None,
    }
}
