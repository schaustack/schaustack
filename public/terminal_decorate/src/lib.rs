use std::borrow::Cow;
use std::fmt::{self, Display, Formatter, Write};

#[derive(Clone, Debug)]
struct Style {
    open: Cow<'static, str>,
    close: u16,
}

impl Style {
    fn new(open: impl Into<Cow<'static, str>>, close: u16) -> Self {
        Self {
            open: open.into(),
            close,
        }
    }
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
fn sgr_cancels(params: &str, close: u16) -> bool {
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

/// A value paired with one ANSI style.
///
/// Values are created by [`Decorate`] methods rather than constructed directly.
/// Displaying the value writes the opening sequence and the wrapped content.
/// It closes the sequence after the content finishes rendering.
/// A reset inside the content is replayed so the remaining text stays styled.
///
/// The type implements [`Decorate`] too, so style calls chain without unwrapping.
/// Each layer owns one style and does not inspect the layers around it.
/// That keeps nested styling composable across many calls.
/// A base value can also be reused because rendering never mutates it.
#[derive(Clone, Debug)]
pub struct Decorated<T> {
    inner: T,
    style: Style,
}

fn wrap<T>(inner: T, style: Style) -> Decorated<T> {
    Decorated { inner, style }
}

/// Writes content while replaying a style after a cancelling reset.
///
/// The writer scans for complete escape sequences across all write calls.
/// A sequence may arrive in several pieces, so partial input stays buffered.
/// Text outside sequences is forwarded directly to the formatter.
/// This keeps ordinary content streaming without collecting the output first.
///
/// A completed SGR sequence is forwarded unchanged to the formatter.
/// When it cancels the active style, the writer appends the opening sequence.
/// The following text then keeps the outer style.
/// Other sequences pass through, preserving nested styles and control codes.
struct ReapplyWriter<'a, 'b> {
    output: &'a mut Formatter<'b>,
    style: &'a Style,
    pending: String,
}

impl<'a, 'b> ReapplyWriter<'a, 'b> {
    fn new(output: &'a mut Formatter<'b>, style: &'a Style) -> Self {
        Self {
            output,
            style,
            pending: String::new(),
        }
    }
    fn finish(self) -> fmt::Result {
        self.output.write_str(&self.pending)
    }
}

impl fmt::Write for ReapplyWriter<'_, '_> {
    fn write_str(&mut self, input: &str) -> fmt::Result {
        let mut rest = input;

        loop {
            if self.pending.is_empty() {
                let Some(position) = rest.find('\x1b') else {
                    return self.output.write_str(rest);
                };
                self.output.write_str(&rest[..position])?;
                self.pending.push('\x1b');
                rest = &rest[position + 1..];
                continue;
            }

            if self.pending == "\x1b" {
                if rest.starts_with('[') {
                    self.pending.push('[');
                    rest = &rest[1..];
                    continue;
                }
                if rest.is_empty() {
                    return Ok(());
                }
                self.output.write_str(&self.pending)?;
                self.pending.clear();
                continue;
            }

            let Some(end) = rest.bytes().position(|byte| (0x40..=0x7e).contains(&byte)) else {
                self.pending.push_str(rest);
                return Ok(());
            };
            self.pending.push_str(&rest[..end]);
            self.pending.push_str(&rest[end..=end]);
            let sequence = std::mem::take(&mut self.pending);
            if sequence.ends_with('m')
                && sgr_cancels(&sequence[2..sequence.len() - 1], self.style.close)
            {
                self.output.write_str(&sequence)?;
                self.output.write_str("\x1b[")?;
                self.output.write_str(&self.style.open)?;
                self.output.write_str("m")?;
            } else {
                self.output.write_str(&sequence)?;
            }
            rest = &rest[end + 1..];
        }
    }
}

impl<T: Display> Display for Decorated<T> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("\x1b[")?;
        formatter.write_str(&self.style.open)?;
        formatter.write_str("m")?;

        let mut writer = ReapplyWriter::new(formatter, &self.style);
        write!(writer, "{}", self.inner)?;
        writer.finish()?;

        write!(formatter, "\x1b[{}m", self.style.close)
    }
}

fn fg(open: &'static str) -> Style {
    Style::new(open, 39)
}

fn bg(open: &'static str) -> Style {
    Style::new(open, 49)
}

/// Wraps a value in ANSI escape sequences.
///
/// The trait is implemented for `&str`, `String`, and `&String`.
/// These cover the common string types without requiring an allocation.
/// `str` itself is unsized, so it is reached through `&str`.
/// Implementations forward the receiver unchanged and only wrap it for display.
///
/// Each style method returns a [`Decorated`] value that renders when displayed.
/// Because `Decorated` also implements this trait, styles chain in any order.
/// No intermediate string is built between calls.
/// Each new call wraps the previous result, so the last style is outermost.
///
/// # Resets
///
/// A decorated value opens one SGR sequence per style and closes it when done.
/// Wrapped content may emit a reset that cancels an outer style.
/// The wrapper replays the opening sequence after that reset.
/// Nested styled text therefore keeps its outer look.
///
/// # Colors
///
/// Named styles map to the 8 and 16 color SGR codes.
/// Indexed and RGB variants accept explicit codes or components.
/// They build the same style wrapper as the named variants.
/// Effects and colors therefore combine without changing how rendering works.
pub trait Decorate: Sized {
    fn bold(self) -> Decorated<Self> {
        wrap(self, Style::new("1", 22))
    }
    fn dim(self) -> Decorated<Self> {
        wrap(self, Style::new("2", 22))
    }
    fn italic(self) -> Decorated<Self> {
        wrap(self, Style::new("3", 23))
    }
    fn underline(self) -> Decorated<Self> {
        wrap(self, Style::new("4", 24))
    }
    fn blink(self) -> Decorated<Self> {
        wrap(self, Style::new("5", 25))
    }
    fn reverse(self) -> Decorated<Self> {
        wrap(self, Style::new("7", 27))
    }
    fn hidden(self) -> Decorated<Self> {
        wrap(self, Style::new("8", 28))
    }
    fn strikethrough(self) -> Decorated<Self> {
        wrap(self, Style::new("9", 29))
    }

    fn black(self) -> Decorated<Self> {
        wrap(self, fg("30"))
    }
    fn red(self) -> Decorated<Self> {
        wrap(self, fg("31"))
    }
    fn green(self) -> Decorated<Self> {
        wrap(self, fg("32"))
    }
    fn yellow(self) -> Decorated<Self> {
        wrap(self, fg("33"))
    }
    fn blue(self) -> Decorated<Self> {
        wrap(self, fg("34"))
    }
    fn magenta(self) -> Decorated<Self> {
        wrap(self, fg("35"))
    }
    fn cyan(self) -> Decorated<Self> {
        wrap(self, fg("36"))
    }
    fn white(self) -> Decorated<Self> {
        wrap(self, fg("37"))
    }

    fn hi_black(self) -> Decorated<Self> {
        wrap(self, fg("90"))
    }
    fn hi_red(self) -> Decorated<Self> {
        wrap(self, fg("91"))
    }
    fn hi_green(self) -> Decorated<Self> {
        wrap(self, fg("92"))
    }
    fn hi_yellow(self) -> Decorated<Self> {
        wrap(self, fg("93"))
    }
    fn hi_blue(self) -> Decorated<Self> {
        wrap(self, fg("94"))
    }
    fn hi_magenta(self) -> Decorated<Self> {
        wrap(self, fg("95"))
    }
    fn hi_cyan(self) -> Decorated<Self> {
        wrap(self, fg("96"))
    }
    fn hi_white(self) -> Decorated<Self> {
        wrap(self, fg("97"))
    }

    fn bg_black(self) -> Decorated<Self> {
        wrap(self, bg("40"))
    }
    fn bg_red(self) -> Decorated<Self> {
        wrap(self, bg("41"))
    }
    fn bg_green(self) -> Decorated<Self> {
        wrap(self, bg("42"))
    }
    fn bg_yellow(self) -> Decorated<Self> {
        wrap(self, bg("43"))
    }
    fn bg_blue(self) -> Decorated<Self> {
        wrap(self, bg("44"))
    }
    fn bg_magenta(self) -> Decorated<Self> {
        wrap(self, bg("45"))
    }
    fn bg_cyan(self) -> Decorated<Self> {
        wrap(self, bg("46"))
    }
    fn bg_white(self) -> Decorated<Self> {
        wrap(self, bg("47"))
    }

    fn bg_hi_black(self) -> Decorated<Self> {
        wrap(self, bg("100"))
    }
    fn bg_hi_red(self) -> Decorated<Self> {
        wrap(self, bg("101"))
    }
    fn bg_hi_green(self) -> Decorated<Self> {
        wrap(self, bg("102"))
    }
    fn bg_hi_yellow(self) -> Decorated<Self> {
        wrap(self, bg("103"))
    }
    fn bg_hi_blue(self) -> Decorated<Self> {
        wrap(self, bg("104"))
    }
    fn bg_hi_magenta(self) -> Decorated<Self> {
        wrap(self, bg("105"))
    }
    fn bg_hi_cyan(self) -> Decorated<Self> {
        wrap(self, bg("106"))
    }
    fn bg_hi_white(self) -> Decorated<Self> {
        wrap(self, bg("107"))
    }

    fn color_code(self, code: u8) -> Decorated<Self> {
        wrap(self, Style::new(format!("38;5;{code}"), 39))
    }
    fn color(self, rgb: u32) -> Decorated<Self> {
        self.color_rgb(
            ((rgb >> 16) & 0xff) as u8,
            ((rgb >> 8) & 0xff) as u8,
            (rgb & 0xff) as u8,
        )
    }
    fn color_rgb(self, red: u8, green: u8, blue: u8) -> Decorated<Self> {
        wrap(self, Style::new(format!("38;2;{red};{green};{blue}"), 39))
    }

    fn bg_color_code(self, code: u8) -> Decorated<Self> {
        wrap(self, Style::new(format!("48;5;{code}"), 49))
    }
    fn bg_color(self, rgb: u32) -> Decorated<Self> {
        self.bg_color_rgb(
            ((rgb >> 16) & 0xff) as u8,
            ((rgb >> 8) & 0xff) as u8,
            (rgb & 0xff) as u8,
        )
    }
    fn bg_color_rgb(self, red: u8, green: u8, blue: u8) -> Decorated<Self> {
        wrap(self, Style::new(format!("48;2;{red};{green};{blue}"), 49))
    }
}

impl Decorate for &str {}
impl Decorate for String {}
impl Decorate for &String {}
impl<T> Decorate for Decorated<T> {}

#[cfg(test)]
mod tests {
    use std::fmt::{self, Display, Formatter};

    use super::{Decorate, fg, wrap};

    struct Fragmented;

    impl Display for Fragmented {
        fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
            formatter.write_str("a\x1b[")?;
            formatter.write_str("0")?;
            formatter.write_str("m")?;
            formatter.write_str("b")
        }
    }

    #[test]
    fn foreground_styles() {
        assert_eq!("x".red().to_string(), "\x1b[31mx\x1b[39m");
        assert_eq!("x".hi_yellow().to_string(), "\x1b[93mx\x1b[39m");
    }

    #[test]
    fn background_styles() {
        assert_eq!("x".bg_blue().to_string(), "\x1b[44mx\x1b[49m");
        assert_eq!("x".bg_hi_cyan().to_string(), "\x1b[106mx\x1b[49m");
    }

    #[test]
    fn effect_styles() {
        assert_eq!("x".bold().to_string(), "\x1b[1mx\x1b[22m");
        assert_eq!("x".dim().to_string(), "\x1b[2mx\x1b[22m");
        assert_eq!("x".underline().to_string(), "\x1b[4mx\x1b[24m");
        assert_eq!("x".strikethrough().to_string(), "\x1b[9mx\x1b[29m");
    }

    #[test]
    fn indexed_and_rgb_colors() {
        assert_eq!("x".color_code(196).to_string(), "\x1b[38;5;196mx\x1b[39m");
        assert_eq!(
            "x".color(0x123abc).to_string(),
            "\x1b[38;2;18;58;188mx\x1b[39m"
        );
        assert_eq!(
            "x".color_rgb(18, 58, 188).to_string(),
            "\x1b[38;2;18;58;188mx\x1b[39m"
        );
    }

    #[test]
    fn background_colors() {
        assert_eq!("x".bg_color_code(22).to_string(), "\x1b[48;5;22mx\x1b[49m");
        assert_eq!(
            "x".bg_color(0x123abc).to_string(),
            "\x1b[48;2;18;58;188mx\x1b[49m"
        );
        assert_eq!(
            "x".bg_color_rgb(18, 58, 188).to_string(),
            "\x1b[48;2;18;58;188mx\x1b[49m"
        );
    }

    #[test]
    fn chained_styles_nest() {
        assert_eq!(
            "x".red().dim().to_string(),
            "\x1b[2m\x1b[31mx\x1b[39m\x1b[22m"
        );
    }

    #[test]
    fn shared_reset_reapplies_outer_style() {
        assert_eq!(
            "x".bold().dim().to_string(),
            "\x1b[2m\x1b[1mx\x1b[22m\x1b[2m\x1b[22m"
        );
        assert_eq!(
            "x".blue().red().to_string(),
            "\x1b[31m\x1b[34mx\x1b[39m\x1b[31m\x1b[39m"
        );
    }

    #[test]
    fn different_reset_does_not_reapply() {
        assert_eq!(
            "x".red().dim().to_string(),
            "\x1b[2m\x1b[31mx\x1b[39m\x1b[22m"
        );
    }

    #[test]
    fn reset_inside_inner_content_reapplies_outer_style() {
        assert_eq!(
            "a\x1b[0mb".red().to_string(),
            "\x1b[31ma\x1b[0m\x1b[31mb\x1b[39m"
        );
    }

    #[test]
    fn fragmented_inner_sequences_are_scanned() {
        assert_eq!(
            wrap(Fragmented, fg("31")).to_string(),
            "\x1b[31ma\x1b[0m\x1b[31mb\x1b[39m"
        );
    }

    #[test]
    fn extended_color_index_is_not_a_reset() {
        assert_eq!(
            "\x1b[38;5;22mX\x1b[39m".bold().to_string(),
            "\x1b[1m\x1b[38;5;22mX\x1b[39m\x1b[22m"
        );
    }

    #[test]
    fn supports_owned_and_borrowed_strings() {
        assert_eq!(String::from("x").red().to_string(), "\x1b[31mx\x1b[39m");

        let owned = String::from("x");
        assert_eq!((&owned).red().to_string(), "\x1b[31mx\x1b[39m");

        let borrowed: &str = "x";
        assert_eq!(borrowed.red().to_string(), "\x1b[31mx\x1b[39m");
    }
}
