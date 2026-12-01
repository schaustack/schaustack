use std::borrow::Cow;

#[derive(Clone, Debug)]
pub(crate) struct Style {
    pub(crate) open: Cow<'static, str>,
    pub(crate) close: u16,
}

impl Style {
    pub(crate) fn new(open: impl Into<Cow<'static, str>>, close: u16) -> Self {
        Self {
            open: open.into(),
            close,
        }
    }
}

pub(crate) fn fg(open: &'static str) -> Style {
    Style::new(open, 39)
}

pub(crate) fn bg(open: &'static str) -> Style {
    Style::new(open, 49)
}

/// Reports whether an SGR parameter string cancels the given closing code.
///
/// A reset is any empty parameter list, code `0`, or the exact closing code.
/// Plain parameters are compared directly against those cases.
/// Malformed parameters are ignored rather than treated as resets.
/// The check only needs to know whether the sequence ends the caller's style.
///
/// Extended color parameters are skipped together with their trailing values.
/// Those values would otherwise look like ordinary SGR codes.
/// The parameter after `38`, `48`, or `58` decides the skip length.
/// A form of `2` uses four values, `5` uses two, and anything else scans normally.
pub(crate) fn sgr_cancels(params: &str, close: u16) -> bool {
    if params.is_empty() {
        return true;
    }

    let mut parts = params.split(';').peekable();
    while let Some(part) = parts.next() {
        if part.is_empty() {
            return true;
        }
        if part.contains(':') {
            continue;
        }

        let Ok(code) = part.parse::<u16>() else {
            continue;
        };
        if code == 0 || code == close {
            return true;
        }
        if matches!(code, 38 | 48 | 58) {
            let skip = match parts.peek().and_then(|value| value.parse::<u16>().ok()) {
                Some(2) => 4,
                Some(5) => 2,
                _ => 0,
            };
            for _ in parts.by_ref().take(skip) {}
        }
    }
    false
}
