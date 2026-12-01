use std::fmt::{self, Display, Formatter};

use crate::Decorate;
use crate::decorated::wrap;
use crate::style::fg;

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

/// A shared reset reapplies the outer style.
///
/// Bold and dim both reset with `22`, so dim's closing reset also ends bold.
/// The wrapper must reopen bold to keep nested output correct.
#[test]
fn reapplies_shared_reset() {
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
fn keeps_distinct_reset() {
    assert_eq!(
        "x".red().dim().to_string(),
        "\x1b[2m\x1b[31mx\x1b[39m\x1b[22m"
    );
}

/// Resets inside the wrapped content restore the outer style.
///
/// The literal `\x1b[0m` ends the current red run, so the wrapper must emit
/// red again for the remaining text before applying its own reset.
#[test]
fn reapplies_after_content_reset() {
    assert_eq!(
        "a\x1b[0mb".red().to_string(),
        "\x1b[31ma\x1b[0m\x1b[31mb\x1b[39m"
    );
}

/// Escape sequences split across writes are still detected.
///
/// `Fragmented` writes the reset as separate `\x1b[`, `0`, and `m` pieces,
/// so scanning must happen on the flattened string rather than per chunk.
#[test]
fn scans_fragmented_sequences() {
    assert_eq!(
        wrap(Fragmented, fg("31")).to_string(),
        "\x1b[31ma\x1b[0m\x1b[31mb\x1b[39m"
    );
}

/// Extended color sequences are not mistaken for a reset.
///
/// `38;5;22` selects a 256-color foreground, and its digits must not be read
/// as a reset that reopens the outer style.
#[test]
fn ignores_extended_color_reset() {
    assert_eq!(
        "\x1b[38;5;22mX\x1b[39m".bold().to_string(),
        "\x1b[1m\x1b[38;5;22mX\x1b[39m\x1b[22m"
    );
}

#[test]
fn accepts_string_types() {
    assert_eq!(String::from("x").red().to_string(), "\x1b[31mx\x1b[39m");

    let owned = String::from("x");
    assert_eq!((&owned).red().to_string(), "\x1b[31mx\x1b[39m");

    let borrowed: &str = "x";
    assert_eq!(borrowed.red().to_string(), "\x1b[31mx\x1b[39m");
}
