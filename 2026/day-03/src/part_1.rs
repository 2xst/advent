use glam::USizeVec2;
use miette::{Context, miette};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::newline,
    combinator::value,
    multi::{many1, separated_list0},
};

const MIN_SQUARE_SIZE: usize = 1;

const CORNER_EIGENVECTORS: [USizeVec2; 4] =
    [USizeVec2::ZERO, USizeVec2::X, USizeVec2::Y, USizeVec2::ONE];

#[tracing::instrument(skip(input), err)]
pub fn solve(input: &str) -> miette::Result<String> {
    let (_, map) = map
        .parse(input)
        .map_err(|err| miette!("{err}"))
        .context("parse ingredients")?;
    let height = map.len();
    let width = map.first().map(|row| row.len()).unwrap_or(0);
    let origin_coordinates = (0..height)
        .flat_map(|y| (0..width).map(move |x| [x, y]))
        .map(USizeVec2::from);
    let any_squares = origin_coordinates.flat_map(|origin| {
        let max_square_size = usize::min(height - origin.y, width - origin.x);
        (MIN_SQUARE_SIZE..max_square_size)
            .map(USizeVec2::splat)
            .map(move |eigenvalue| {
                CORNER_EIGENVECTORS.map(|eigenvector| origin + eigenvector * eigenvalue)
            })
    });
    let tree_squares = any_squares.filter(|corners| {
        corners
            .iter()
            .map(|coordinate| map.get(coordinate.y).unwrap().get(coordinate.x).unwrap())
            .all(|spot| matches!(spot, Spot::Tree))
    });
    Ok(tree_squares.count().to_string())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Tree,
    Ground,
}

fn map(input: &str) -> IResult<&str, Vec<Vec<Spot>>> {
    separated_list0(newline, many1(spot)).parse(input)
}

fn spot(input: &str) -> IResult<&str, Spot> {
    alt((value(Spot::Ground, tag(".")), value(Spot::Tree, tag("#")))).parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_log::test]
    fn examples_work() -> miette::Result<()> {
        [
            [
                "\
#...#
.....
.....
.....
#...#\
",
                "1",
            ],
            [
                "\
.#..#
.....
.....
.#..#
.....\
",
                "1",
            ],
            [
                "\
.....
.....
.##..
.##..
.....\
",
                "1",
            ],
            [
                "\
#.###
.##.#
##.##
.#.#.
.##.#\
",
                "1",
            ],
            [
                "\
#..#
.##.
.##.
#..#\
",
                "2",
            ],
            [
                "\
#...#
.....
..#.#
.....
#.#.#\
",
                "2",
            ],
            [
                "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#\
",
                "2",
            ],
            [
                "\
.##..
.##.#
.....
#.##.
..##.\
",
                "2",
            ],
            [
                "\
#.#.#
.....
#.#.#
.....
#.#.#\
",
                "5",
            ],
            [
                "\
#####
#####
#####
#####
#####\
",
                "30",
            ],
        ]
        .into_iter()
        .try_for_each(|[input, expected]| {
            let solution = solve(input)?;
            assert_eq!(solution, expected);
            Ok(())
        })
    }
}
