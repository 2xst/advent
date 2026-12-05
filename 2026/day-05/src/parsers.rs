use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{space1, u32},
    combinator::value,
    multi::separated_list0,
    sequence::{delimited, preceded, separated_pair},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Noop,
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace { from: u32, to: u32 },
    Octal,
    Backspace,
}

pub fn buttons(input: &str) -> IResult<&str, Vec<Button>> {
    separated_list0(space1, button).parse(input)
}

pub fn button(input: &str) -> IResult<&str, Button> {
    delimited(
        tag("["),
        alt((
            separated_pair(u32, tag("->"), u32).map(|(from, to)| Button::Replace { from, to }),
            u32.map(Button::Append),
            preceded(tag("*"), u32).map(Button::Multiply),
            preceded(tag("/"), u32).map(Button::Divide),
            value(Button::Octal, tag("oct")),
            value(Button::Backspace, tag("bksp")),
        )),
        tag("]"),
    )
    .parse(input)
}

#[cfg(test)]
mod tests {
    use miette::IntoDiagnostic;

    use super::*;

    #[test_log::test]
    fn example_works() -> miette::Result<()> {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let expected = vec![
            Button::Append(9),
            Button::Multiply(9),
            Button::Divide(2),
            Button::Replace { from: 1, to: 9 },
            Button::Octal,
            Button::Backspace,
        ];
        let (rest, solution) = buttons
            .parse(input)
            .map_err(|err| err.to_owned())
            .into_diagnostic()?;
        assert_eq!(solution, expected);
        assert!(rest.is_empty());
        Ok(())
    }
}
