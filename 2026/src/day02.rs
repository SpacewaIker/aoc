use std::collections::HashMap;
use aoc_runner_derive::aoc;
use itertools::Itertools;

fn color(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unknown color: {}", c),
    }
}

#[aoc(day2, part1)]
fn solve_part1(input: &str) -> i32 {
    let mut pos = 0;
    for c in input.chars() {
        let c = color(c);
        let current = pos % 6;
        let movement = (c - current).rem_euclid(6);
        pos += if movement == 0 { 6 } else { movement };
    }

    pos
}

#[aoc(day2, part2)]
fn solve_part2(input: &str) -> i32 {
    let counts = input.chars().fold(HashMap::new(), |mut m, c| {
        m.entry(c).and_modify(|e| *e += 1).or_insert(1i32);
        m
    });

    let mut dist = 0;

    let mut last_letter = 'r';
    for next_letter in ['r', 'v', 'b', 'g', 'y', 'o'] {
        if let Some(&count) = counts.get(&next_letter) {
            // add distance to go from last_letter to first of next_letter
            let changeover = (color(next_letter) - color(last_letter)).rem_euclid(6);
            dist += if changeover == 0 { 6 } else { changeover };
            // add distances for each movement within the same letter
            dist += count.saturating_sub(1) * 6;
            
            last_letter = next_letter;
        }
    }
    
    dist
}

#[aoc(day2, part2, sort)]
fn solve_part2_sort(input: &str) -> i32 {
    let sorted = input.chars().sorted_unstable_by_key(|&c| match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => panic!("Unknown color: {}", c),
    }).collect::<String>();
    solve_part1(&sorted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_day2_part1(#[case] input: &str, #[case] expected: i32) {
        assert_eq!(solve_part1(input), expected);
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_day2_part2(#[case] input: &str, #[case] expected: i32) {
        assert_eq!(solve_part2(input), expected);
    }
}
