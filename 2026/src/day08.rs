use aoc_runner_derive::{aoc, aoc_generator};

struct ParsedInput {
    seed: String,
    start: usize,
    length: usize,
}

#[aoc_generator(day8)]
fn input_generator(input: &str) -> Option<ParsedInput> {
    let mut lines = input.lines();

    let seed = lines.next()?.split_whitespace().skip(1).next()?.to_owned();
    let start = lines
        .next()?
        .split_whitespace()
        .last()?
        .parse::<usize>()
        .ok()?
        - 1;
    let length = lines.next()?.split_whitespace().last()?.parse().ok()?;

    Some(ParsedInput {
        seed,
        start,
        length,
    })
}

#[aoc(day8, part1)]
fn solve_part1(input: &ParsedInput) -> String {
    let mut string = input.seed.chars().collect::<Vec<char>>();
    let required_length = input.start + input.length;

    let mut i = 0;
    while string.len() < required_length {
        for j in (i..i + i + 1).rev() {
            string.push(string[j]);
        }
        i += 1;
    }

    string[input.start..input.start + input.length]
        .into_iter()
        .collect()
}

#[aoc(day8, part2)]
fn solve_part2(input: &ParsedInput) -> String {
    solve_by_index(input, 100_000_000_000_000)
}

fn solve_by_index(input: &ParsedInput, start_offset: usize) -> String {
    fn get_step_offset(seed_len: usize, i: usize) -> (usize, usize) {
        let n = i - seed_len;

        // use quadratic formula to get the step number directly
        // we want the smallest step such that the last index within the step is covered
        // step N covers indices [seed_len + K - N, seed_len + K - 1] where K = sum(1..N)
        // so we want smallest step N such that i <= (seed_len + K - 1), or i < (seed_len + K)
        // i < seed_len + K = seed_len + sum(1..N) = seed_len + (N (N + 1))/2
        // (N (N + 1))/2 > i - seed_len    =>    N > (sqrt(1 + 8 (i - seed_len)) - 1) / 2  N > X => N = floor(X) + 1
        let step = (1 + ((1 + 8 * n) as f64).sqrt() as usize) / 2;
        let range_start = seed_len + step * (step - 1) / 2;

        (step, i - range_start)
    }
    fn get_base_index(seed: &str, i: usize) -> usize {
        if i < seed.len() {
            i
        } else {
            let (step, offset) = get_step_offset(seed.len(), i);
            // indices: [step - 1, step, step + 1, ..., step + step - 2]
            let index = step + step - 2 - offset;
            get_base_index(seed, index)
        }
    }

    let start = input.start + start_offset;
    let chars = input.seed.chars().collect::<Vec<char>>();

    (start..start + input.length)
        .map(|index| {
            let index = get_base_index(&input.seed, index);
            chars[index]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day8_part1() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        let parsed = input_generator(input).unwrap();
        let expected = "dceacbed";

        assert_eq!(solve_part1(&parsed), expected);
    }

    #[test]
    fn test_day8_by_index() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        let parsed = input_generator(input).unwrap();
        let expected = "dceacbed";

        assert_eq!(solve_by_index(&parsed, 0), expected);
    }

    #[test]
    fn test_day8_part2() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        let parsed = input_generator(input).unwrap();
        let expected = "edebcaac";

        assert_eq!(solve_part2(&parsed), expected);
    }
}
