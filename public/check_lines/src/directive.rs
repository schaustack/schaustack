const WIDTH_KEY: &str = "width:";
const COUNT_KEY: &str = "count:";

#[derive(Clone, Copy)]
struct CommentSyntax {
    line: Option<&'static str>,
    block: Option<(&'static str, &'static str)>,
}

impl CommentSyntax {
    fn for_path(path: &str) -> Option<Self> {
        let extension = path.rsplit_once('.')?.1.to_ascii_lowercase();
        let block_c = Some(("/*", "*/"));
        match extension.as_str() {
            "rs" | "js" | "jsx" | "ts" | "tsx" | "mjs" | "cjs" | "java" | "go" | "swift" | "kt"
            | "kts" | "c" | "h" | "cc" | "cpp" | "hpp" | "cs" | "php" => Some(Self {
                line: Some("//"),
                block: block_c,
            }),
            "py" | "sh" | "bash" | "ps1" | "rb" | "yaml" | "yml" | "toml" => Some(Self {
                line: Some("#"),
                block: None,
            }),
            "html" | "htm" | "md" | "markdown" => Some(Self {
                line: None,
                block: Some(("<!--", "-->")),
            }),
            "css" | "scss" | "less" => Some(Self {
                line: None,
                block: block_c,
            }),
            _ => None,
        }
    }
}

/// Reads per-file limit overrides from comments in the source text.
///
/// A directive only raises a limit, so a comment cannot make a file stricter
/// than the matching config. The file extension selects the comment syntax,
/// so markers inside strings or Markdown code fences are not directives.
/// Supported forms are `//`, `/* ... */`, `<!-- ... -->`, and `#`.
pub(crate) fn limits(
    content: &str,
    path: &str,
    mut width: usize,
    mut count: usize,
) -> (usize, usize) {
    let Some(syntax) = CommentSyntax::for_path(path) else {
        return (width, count);
    };
    let mut block: Option<&'static str> = None;
    for line in content.lines() {
        let text = match block {
            Some(end) => {
                if line.contains(end) {
                    block = None;
                }
                line
            }
            None => match find_comment(line, &syntax) {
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
            width = width.max(value);
        }
        if let Some(value) = parse_value(text, COUNT_KEY) {
            count = count.max(value);
        }
    }
    (width, count)
}

fn find_comment(line: &str, syntax: &CommentSyntax) -> Option<(usize, Option<&'static str>)> {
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
        if syntax.line.is_some_and(|needle| rest.starts_with(needle)) {
            return Some((index, None));
        }
        if let Some((open, end)) = syntax.block
            && rest.starts_with(open)
        {
            return Some((index, Some(end)));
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
    use super::limits;

    #[test]
    fn reads_line_comment_directives() {
        assert_eq!(
            limits("// width:120 count:500\n", "lib.rs", 100, 300),
            (120, 500)
        );
    }

    #[test]
    fn reads_block_comment_directives_across_lines() {
        let source = "/*\nwidth: 140\ncount: 40\n*/\nfn main() {}\n";
        assert_eq!(limits(source, "lib.rs", 100, 300), (140, 300));
    }

    #[test]
    fn reads_html_and_hash_directives() {
        assert_eq!(
            limits("<!-- width:110 -->\n", "page.html", 100, 300),
            (110, 300)
        );
        assert_eq!(limits("# count: 450\n", "script.py", 100, 300), (100, 450));
    }

    #[test]
    fn ignores_markers_inside_strings() {
        let source = "let a = \"// width:120 count:500\";\nlet b = \"/* width:140 */\";\n";
        assert_eq!(limits(source, "lib.rs", 100, 300), (100, 300));
    }

    #[test]
    fn ignores_markdown_code_fences() {
        let source = "```rust\n// width:120 count:500\n```\n";
        assert_eq!(limits(source, "README.md", 100, 300), (100, 300));
    }

    #[test]
    fn requires_key_word_boundaries() {
        assert_eq!(
            limits("// account: 500 max-width: 200\n", "lib.rs", 100, 300),
            (100, 300)
        );
    }

    #[test]
    fn directives_only_raise_limits() {
        assert_eq!(
            limits("// width:80 count:20\n", "lib.rs", 100, 300),
            (100, 300)
        );
    }

    #[test]
    fn ignores_text_without_a_directive() {
        assert_eq!(
            limits("// just a comment\n", "lib.rs", 100, 300),
            (100, 300)
        );
    }
}
