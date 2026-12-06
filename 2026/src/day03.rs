use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

type ParsedInput = Vec<Vec<bool>>;

#[aoc_generator(day3)]
fn input_generator(input: &str) -> ParsedInput {
    input
        .lines()
        .map(|l| l.chars().map(|c| c == '#').collect())
        .collect()
}

#[aoc(day3, part1)]
fn solve_part1(input: &ParsedInput) -> u32 {
    let width = input.first().unwrap().len();
    let height = input.len();
    let mut count = 0;

    for (left, top) in (0..width - 1).cartesian_product(0..height - 1) {
        if !input[top][left] {
            continue;
        }

        let max_side_length = (width - left - 1).min(height - top - 1);
        for side_length in 1..=max_side_length {
            let right = left + side_length;
            let bottom = top + side_length;

            if input[top][right] && input[bottom][left] && input[bottom][right] {
                count += 1;
            }
        }
    }

    count
}

#[aoc(day3, part2)]
fn solve_part2(input: &ParsedInput) -> u32 {
    let width = input.first().unwrap().len();
    let height = input.len();
    let mut count = 0;

    for top_left in (0..height - 1).cartesian_product(0..width - 1) {
        if !input[top_left.0][top_left.1] {
            continue;
        }

        for top_right in (top_left.0..height).cartesian_product(top_left.1 + 1..width) {
            if !input[top_right.0][top_right.1] {
                continue;
            }

            let hor_dx = top_right.1 - top_left.1;
            let hor_dy = top_right.0 - top_left.0;
            let vert_dx = hor_dy;
            let vert_dy = hor_dx;

            if vert_dx > top_left.1
                || vert_dy + top_left.0 >= height
                || vert_dx > top_right.1
                || vert_dy + top_right.0 >= height
            {
                continue;
            }
            let bot_left = (top_left.0 + vert_dy, top_left.1 - vert_dx);
            let bot_right = (top_right.0 + vert_dy, top_right.1 - vert_dx);
            if input[bot_left.0][bot_left.1] && input[bot_right.0][bot_right.1] {
                count += 1;
            }
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        r"#...#
.....
.....
.....
#...#",
        1
    )]
    #[case(
        r".#..#
.....
.....
.#..#
.....",
        1
    )]
    #[case(
        r".....
.....
.##..
.##..
.....",
        1
    )]
    #[case(
        r"#.###
.##.#
##.##
.#.#.
.##.#",
        1
    )]
    #[case(
        r"#..#
.##.
.##.
#..#",
        2
    )]
    #[case(
        r"#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        2
    )]
    #[case(
        r"#.#.#
.....
#.#.#
.....
#.#.#",
        5
    )]
    #[case(
        r"#####
#####
#####
#####
#####",
        30
    )]
    fn test_day3_part1(#[case] input: &str, #[case] expected: u32) {
        let parsed = input_generator(input);

        assert_eq!(solve_part1(&parsed), expected);
    }

    #[rstest]
    #[case(
        r"#...#
.....
.....
.....
#...#",
        1
    )]
    #[case(
        r".#...
....#
.....
#....
...#.",
        1
    )]
    #[case(
        r"..#..
.....
#...#
.....
..#..",
        1
    )]
    #[case(
        r"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        6
    )]
    #[case(
        r"#.###
.##.#
##.##
.#.#.
.##.#",
        5
    )]
    #[case(
        r"#######
#######
#######
#######
#######
#######
#######",
        196
    )]
    fn test_day3_part2(#[case] input: &str, #[case] expected: u32) {
        let parsed = input_generator(input);

        assert_eq!(solve_part2(&parsed), expected);
    }
}
