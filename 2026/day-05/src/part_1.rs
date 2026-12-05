use std::{collections::HashSet, iter};

use itertools::Itertools;
use miette::{Context, IntoDiagnostic};
use nom::Parser;

use crate::parsers::{Button, buttons};

const MAX_BUTTON_PRESSES: usize = 3;

#[tracing::instrument(skip(input), err)]
pub fn solve(input: &str) -> miette::Result<u32> {
    let (_, buttons) = buttons
        .parse(input)
        .map_err(|err| err.to_owned())
        .into_diagnostic()
        .context("parse buttons")?;
    let press_sequences = iter::repeat_n(
        buttons.iter().chain(iter::once(&Button::Noop)),
        MAX_BUTTON_PRESSES,
    )
    .multi_cartesian_product();
    let reachable_numbers = press_sequences
        .map(|pressed_buttons| pressed_buttons.into_iter().fold(0, press_button))
        .collect::<HashSet<_>>();
    Ok(reachable_numbers.into_iter().sum())
}

fn press_button(dial: u32, button: &Button) -> u32 {
    match button {
        Button::Noop => dial,
        Button::Append(n) => dial * 10 + n,
        Button::Multiply(n) => dial * n,
        Button::Divide(n) => dial / n,
        Button::Replace { from, to } => dial
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .unwrap(),
        Button::Octal => to_octal(dial),
        Button::Backspace => dial / 10,
    }
}

fn to_octal(n: u32) -> u32 {
    digits_in_base(n, 8)
        .zip(0..)
        .map(|(digit, significance)| digit * u32::pow(10, significance))
        .sum()
}

fn digits_in_base(n: u32, base: u32) -> impl Iterator<Item = u32> {
    iter::successors(Some(n), move |n| match n / base {
        0 => None,
        n => Some(n),
    })
    .map(move |n| n % base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_log::test]
    fn example_works() -> miette::Result<()> {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let expected = 4268;
        let solution = solve(input)?;
        assert_eq!(solution, expected);
        Ok(())
    }
}
