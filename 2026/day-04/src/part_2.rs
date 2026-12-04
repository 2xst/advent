use std::fmt;

use miette::{Context, IntoDiagnostic};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{newline, satisfy},
    combinator::{opt, value},
    multi::many1,
    sequence::terminated,
};

#[tracing::instrument(skip(input), err)]
pub fn solve(input: &str) -> miette::Result<String> {
    let (_, barcode) = barcode
        .parse(input)
        .map_err(|err| err.to_owned())
        .into_diagnostic()
        .context("parse barcodes")?;
    let total_operations = min_operations(&barcode);
    Ok(total_operations.to_string())
}

#[tracing::instrument(ret(level = "debug"))]
fn min_operations(barcode: &[Color]) -> usize {
    (1..=barcode.len())
        .find(|sequence_len| {
            barcode
                .chunks(*sequence_len)
                .try_fold(
                    vec![Color::Any; *sequence_len],
                    |mut known_colors, sequence| {
                        known_colors
                            .iter_mut()
                            .zip(sequence)
                            .filter(|(_, new_color)| matches!(new_color, Color::Known(_)))
                            .try_for_each(|(existing_color, new_color)| {
                                if existing_color == new_color {
                                    *existing_color = *new_color;
                                    Some(())
                                } else {
                                    None
                                }
                            })
                            .map(|()| known_colors)
                    },
                )
                .is_some()
        })
        .unwrap()
}

#[derive(Clone, Copy)]
enum Color {
    Any,
    Known(char),
}

fn barcode(input: &str) -> IResult<&str, Vec<Color>> {
    many1(terminated(color, opt(newline))).parse(input)
}

fn color(input: &str) -> IResult<&str, Color> {
    alt((value(Color::Any, tag("?")), alpha_char.map(Color::Known))).parse(input)
}

fn alpha_char(input: &str) -> IResult<&str, char> {
    satisfy(char::is_alphabetic).parse(input)
}

impl Color {
    fn color_code(&self) -> &char {
        match self {
            Color::Any => &'?',
            Color::Known(color_code) => color_code,
        }
    }
}

impl PartialEq for Color {
    fn eq(&self, other: &Self) -> bool {
        match [self, other] {
            [Self::Known(a), Self::Known(b)] => a == b,
            _ => true,
        }
    }
}

impl Eq for Color {}

impl fmt::Debug for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.color_code().fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_log::test]
    fn example_works() -> miette::Result<()> {
        let input = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r\
";
        let expected = "16";
        let solution = solve(input)?;
        assert_eq!(solution, expected);
        Ok(())
    }
}
