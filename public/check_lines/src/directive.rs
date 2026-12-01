use crate::comment::Markers;

const WIDTH_KEY: &str = "width:";
const COUNT_KEY: &str = "count:";
const TITLE_KEY: &str = "title:";
const LIST_KEY: &str = "list:";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Limits {
    pub width: usize,
    pub count: usize,
    pub title: usize,
    pub list: usize,
}

/// Reads per-file limit overrides from comments in the source text.
///
/// A directive only raises a limit, so a comment cannot make a file stricter
/// than the matching config. The configured markers decide which comments are
/// read, so Markdown can ignore comments inside a code fence. Quote tracking
/// keeps markers inside strings from matching.
pub(crate) fn limits(content: &str, markers: &Markers, mut limits: Limits) -> Limits {
    let mut block: Option<&str> = None;
    for line in content.lines() {
        let text = match block {
            Some(end) => {
                if line.contains(end) {
                    block = None;
                }
                line
            }
            None => match find_comment(line, markers) {
                Some((index, Some(end))) => {
                    let text = &line[index..];
                    if !text.contains(end) {
                        block = Some(end);
                    }
                    text
                }
                Some((index, None)) => &line[index..],
                None => continue,
            },
        };
        if let Some(value) = parse_value(text, WIDTH_KEY) {
            limits.width = limits.width.max(value);
        }
        if let Some(value) = parse_value(text, COUNT_KEY) {
            limits.count = limits.count.max(value);
        }
        if let Some(value) = parse_value(text, TITLE_KEY) {
            limits.title = limits.title.max(value);
        }
        if let Some(value) = parse_value(text, LIST_KEY) {
            limits.list = limits.list.max(value);
        }
    }
    limits
}

fn find_comment<'a>(line: &str, markers: &'a Markers) -> Option<(usize, Option<&'a str>)> {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (index, character) in line.char_indices() {
        if let Some(active) = quote {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == active {
                quote = None;
            }
            continue;
        }
        if opens_quote(line, index, character) {
            quote = Some(character);
            continue;
        }
        let rest = &line[index..];
        if markers
            .lines
            .iter()
            .any(|needle| rest.starts_with(needle.as_str()))
        {
            return Some((index, None));
        }
        for (open, end) in &markers.blocks {
            if rest.starts_with(open.as_str()) {
                return Some((index, Some(end.as_str())));
            }
        }
    }
    None
}

fn opens_quote(line: &str, index: usize, character: char) -> bool {
    match character {
        '"' | '`' => true,
        '\'' => line[index + character.len_utf8()..].contains('\''),
        _ => false,
    }
}

fn parse_value(text: &str, key: &str) -> Option<usize> {
    let lower = text.to_ascii_lowercase();
    for (index, _) in lower.match_indices(key) {
        let boundary = lower[..index].chars().next_back().is_none_or(|character| {
            !character.is_ascii_alphanumeric() && character != '_' && character != '-'
        });
        if !boundary {
            continue;
        }
        let start = index + key.len();
        let digits = lower[start..]
            .chars()
            .skip_while(|character| character.is_whitespace())
            .take_while(|character| character.is_ascii_digit())
            .collect::<String>();
        if !digits.is_empty() {
            return digits.parse().ok();
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{Limits, limits};
    use crate::comment::Markers;

    fn base() -> Limits {
        Limits {
            width: 100,
            count: 300,
            title: 65,
            list: 80,
        }
    }

    fn slash() -> Markers {
        Markers::new(&["//"], &[("/*", "*/")])
    }

    fn mixed() -> Markers {
        Markers::new(&["#"], &[("<!--", "-->")])
    }

    #[test]
    fn reads_line_directives() {
        assert_eq!(
            limits("// width:120 count:500\n", &slash(), base()),
            Limits {
                width: 120,
                count: 500,
                ..base()
            }
        );
    }

    #[test]
    fn reads_block_directives() {
        let source = "/*\nwidth: 140\ncount: 40\n*/\nfn main() {}\n";
        assert_eq!(
            limits(source, &slash(), base()),
            Limits {
                width: 140,
                ..base()
            }
        );
    }

    #[test]
    fn reads_custom_directives() {
        assert_eq!(
            limits("<!-- width:110 -->\n", &mixed(), base()),
            Limits {
                width: 110,
                ..base()
            }
        );
        assert_eq!(
            limits("# count: 450\n", &mixed(), base()),
            Limits {
                count: 450,
                ..base()
            }
        );
    }

    #[test]
    fn reads_title_and_list() {
        assert_eq!(
            limits("// title: 90 list: 120\n", &slash(), base()),
            Limits {
                title: 90,
                list: 120,
                ..base()
            }
        );
    }

    #[test]
    fn ignores_string_markers() {
        let source = "let a = \"// width:120 count:500\";\nlet b = \"/* width:140 */\";\n";
        assert_eq!(limits(source, &slash(), base()), base());
    }

    #[test]
    fn ignores_code_fences() {
        let source = "```rust\n// width:120 count:500\n```\n";
        assert_eq!(limits(source, &Markers::markdown(), base()), base());
    }

    /// Directive keys must start a word.
    ///
    /// `account:` and `max-width:` contain the key text but not at a word
    /// boundary, so neither may raise a limit.
    #[test]
    fn requires_word_boundaries() {
        assert_eq!(
            limits("// account: 500 max-width: 200\n", &slash(), base()),
            base()
        );
    }

    /// Directives only raise limits, never lower them.
    ///
    /// Every value in the comment is below the config, so the returned limits
    /// stay exactly at the starting point.
    #[test]
    fn only_raises_limits() {
        assert_eq!(
            limits("// width:80 count:20 title:30 list:40\n", &slash(), base()),
            base()
        );
    }

    #[test]
    fn ignores_plain_comments() {
        assert_eq!(limits("// just a comment\n", &slash(), base()), base());
    }
}
