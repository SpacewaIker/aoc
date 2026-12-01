use std::collections::HashMap;
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

type ParsedInput = HashMap<u32, i32>;

#[aoc_generator(day1)]
fn input_generator(input: &str) -> ParsedInput {
    input.lines().map(|x| x.parse().unwrap()).fold(HashMap::new(), |mut count, id| {
        count.entry(id).and_modify(|e| *e += 1).or_insert(1);
        count
    })
}

#[aoc(day1, part1)]
fn solve_part1(input: &ParsedInput) -> u32 {
    let sorted = input.into_iter().sorted_unstable_by_key(|&(_, count)| -count).collect::<Vec<_>>();
    sorted[0].0 * sorted[1].0 * sorted[2].0
}

#[aoc(day1, part2)]
fn solve_part2(input: &ParsedInput) -> u32 {
    let sorted = input.into_iter().sorted_unstable_by_key(|&(_, count)| count).collect::<Vec<_>>();
    sorted[0].0 * sorted[1].0 * sorted[2].0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day1_part1() {
        let input = "57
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
76";
        let parsed = input_generator(input);
        let expected = 186276;

        assert_eq!(solve_part1(&parsed), expected);
    }

    #[test]
    fn test_day1_part2() {
        let input = "57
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
76";
        let parsed = input_generator(input);
        let expected = 193050;

        assert_eq!(solve_part2(&parsed), expected);
    }
}


