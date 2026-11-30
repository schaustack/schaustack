use std::fmt::{self, Display, Formatter, Write};

use crate::style::{Style, sgr_cancels};

/// A value paired with one ANSI style.
///
/// Values are created by [`crate::Decorate`] methods rather than constructed directly.
/// Displaying the value writes the opening sequence and the wrapped content.
/// It closes the sequence after the content finishes rendering.
/// A reset inside the content is replayed so the remaining text stays styled.
///
/// The type implements [`crate::Decorate`] too, so style calls chain without unwrapping.
/// Each layer owns one style and does not inspect the layers around it.
/// That keeps nested styling composable across many calls.
/// A base value can also be reused because rendering never mutates it.
#[derive(Clone, Debug)]
pub struct Decorated<T> {
    inner: T,
    style: Style,
}

pub(crate) fn wrap<T>(inner: T, style: Style) -> Decorated<T> {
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
