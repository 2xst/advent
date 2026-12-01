use std::{collections::HashMap, ops::Mul};

use nom::{IResult, Parser, character::complete};
use tap::Tap;

const SELECT_SIZE: usize = 3;

#[tracing::instrument(skip(input), err)]
pub fn solve(input: &str) -> miette::Result<String> {
    let counts_by_id = ids(input).fold(HashMap::new(), |mut counts_by_id, id| {
        *counts_by_id.entry(id).or_insert(0_usize) += 1;
        counts_by_id
    });
    let ids = counts_by_id
        .keys()
        .copied()
        .collect::<Vec<_>>()
        .tap_mut(|ids| ids.sort_unstable_by_key(|id| counts_by_id.get(id)));
    let most_common = ids.get(ids.len().saturating_sub(SELECT_SIZE)..).unwrap();
    let product = most_common.iter().copied().reduce(Mul::mul).unwrap_or(1);
    Ok(product.to_string())
}

fn ids(input: &str) -> impl Iterator<Item = u32> {
    input
        .lines()
        .filter_map(|line| id.parse(line).map(|(_, rotation)| rotation).ok())
}

fn id(input: &str) -> IResult<&str, u32> {
    complete::u32.parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_log::test]
    fn example_works() -> miette::Result<()> {
        let input = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
        let expected = "186276";
        let solution = solve(input)?;
        assert_eq!(solution, expected);
        Ok(())
    }
}
