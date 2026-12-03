use glam::{ISizeVec2, USizeVec2};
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
const MIN_SQUARE_ANGLE: usize = 0;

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
        let max_dy = height - origin.y;
        let max_dx = width - origin.x;
        (MIN_SQUARE_SIZE..max_dx)
            .flat_map(move |dx| (MIN_SQUARE_ANGLE..max_dy).map(move |dy| [dx, dy]))
            .map(USizeVec2::from)
            .map(|top_side_vec| {
                let top_side_vec = ISizeVec2::try_from(top_side_vec).unwrap();
                let left_side_vec = ISizeVec2::new(-top_side_vec.y, top_side_vec.x);
                [
                    ISizeVec2::ZERO,
                    top_side_vec,
                    left_side_vec,
                    top_side_vec + left_side_vec,
                ]
            })
            .filter_map(move |corner_vectors| {
                corner_vectors.try_map(move |corner_vec| origin.checked_add_signed(corner_vec))
            })
    });
    let tree_squares = any_squares.filter(|corners| {
        corners.iter().all(|coordinate| {
            map.get(coordinate.y)
                .and_then(|row| row.get(coordinate.x))
                .is_some_and(|spot| matches!(spot, Spot::Tree))
        })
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
.#...
....#
.....
#....
...#.\
",
                "1",
            ],
            [
                "\
..#..
.....
#...#
.....
..#..\
",
                "1",
            ],
            [
                "\
....#..
.......
#......
.......
......#
.......
..#....\
",
                "1",
            ],
            [
                "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#\
",
                "6",
            ],
            [
                "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..\
",
                "6",
            ],
            [
                "\
#.###
.##.#
##.##
.#.#.
.##.#\
",
                "5",
            ],
            [
                "\
#######
#######
#######
#######
#######
#######
#######\
",
                "196",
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
