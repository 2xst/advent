use std::{collections::HashSet, iter, ops::ControlFlow};

use miette::{Context, IntoDiagnostic};
use nom::Parser;

use crate::parsers::{Button, buttons};

#[tracing::instrument(skip(input), err)]
pub fn solve(input: &str) -> miette::Result<u32> {
    let (_, buttons) = buttons
        .parse(input)
        .map_err(|err| err.to_owned())
        .into_diagnostic()
        .context("parse buttons")?;
    let reachable_numbers = iter::repeat(buttons.iter())
        .try_fold(
            iter::once(0).collect::<HashSet<_>>(),
            |mut reached_numbers, next_presses| {
                let new_numbers = reached_numbers
                    .iter()
                    .copied()
                    .flat_map(|dial| {
                        next_presses
                            .clone()
                            .filter_map(move |button| press_button(dial, button))
                    })
                    .filter(|&new_number| {
                        !reached_numbers.contains(&new_number) && new_number < u32::pow(10, 4)
                    })
                    .collect::<Vec<_>>();
                if new_numbers.is_empty() {
                    ControlFlow::Break(reached_numbers)
                } else {
                    reached_numbers.extend(new_numbers);
                    ControlFlow::Continue(reached_numbers)
                }
            },
        )
        .break_value()
        .unwrap();
    Ok(reachable_numbers.into_iter().sum())
}

fn press_button(dial: u32, button: &Button) -> Option<u32> {
    match button {
        Button::Noop => unreachable!(),
        Button::Append(n) => dial.checked_mul(10)?.checked_add(*n),
        Button::Multiply(n) => dial.checked_mul(*n),
        Button::Divide(n) => Some(dial / n),
        Button::Replace { from, to } => dial
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .ok(),
        Button::Octal => to_octal(dial),
        Button::Backspace => Some(dial / 10),
    }
}

fn to_octal(n: u32) -> Option<u32> {
    digits_in_base(n, 8)
        .zip(0..)
        .map(|(digit, significance)| u32::checked_pow(10, significance)?.checked_mul(digit))
        .try_fold(0, |sum, number_part| u32::checked_add(sum, number_part?))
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
        let expected = 35332647;
        let solution = solve(input)?;
        assert_eq!(solution, expected);
        Ok(())
    }
}
