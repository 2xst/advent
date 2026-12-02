use std::cmp::Reverse;

use tap::Tap;

#[tracing::instrument(skip(input), err)]
pub fn solve(input: &str) -> miette::Result<String> {
    let rearranged_program = program(input).collect::<Vec<_>>().tap_mut(|program| {
        program.sort_unstable_by_key(|waypoint| {
            Reverse((*waypoint == Waypoint::default(), u8::from(*waypoint)))
        });
    });
    let distance = rearranged_program
        .into_iter()
        .scan(Waypoint::Red, |curr, next| {
            let distance = curr.distance_to_next(next);
            *curr = next;
            Some(distance)
        })
        .map(u32::from)
        .sum::<u32>();
    Ok(distance.to_string())
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Waypoint {
    #[default]
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

fn program(input: &str) -> impl Iterator<Item = Waypoint> {
    input
        .chars()
        .filter_map(|char| Waypoint::try_from(char).ok())
}

impl Waypoint {
    const COUNT: u8 = std::mem::variant_count::<Self>() as u8;

    fn distance_to_next(self, other: Self) -> u8 {
        let from = u8::from(self);
        let to = u8::from(other);
        if from < to {
            to - from
        } else {
            Self::COUNT + to - from
        }
    }
}

impl TryFrom<char> for Waypoint {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            _ => Err(()),
        }
    }
}

impl From<Waypoint> for u8 {
    fn from(value: Waypoint) -> Self {
        value as Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_log::test]
    fn examples_work() -> miette::Result<()> {
        [
            ["rybryb", "32"],
            ["vrvbvg", "33"],
            ["groovyyoyo", "55"],
            ["roygbvroygbvroygbv", "103"],
        ]
        .into_iter()
        .try_for_each(|[input, expected]| {
            let solution = solve(input)?;
            assert_eq!(solution, expected);
            Ok(())
        })
    }
}
