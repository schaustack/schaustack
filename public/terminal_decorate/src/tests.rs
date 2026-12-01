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
