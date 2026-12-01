use crate::decorated::{Decorated, wrap};
use crate::style::{Style, bg, fg};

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
