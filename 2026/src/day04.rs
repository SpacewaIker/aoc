use aoc_runner_derive::aoc;

fn part1_barcode(input: &[char]) -> u32 {
    'pattern_search: for pattern_length in 1.. {
        let slices = input.chunks(pattern_length);

        let mut pattern = vec!['?'; pattern_length];
        for slice in slices.clone().chain(slices) {
            for (i, &c) in slice.iter().enumerate() {
                let p = pattern[i];

                if c == '?' || c == p {
                    continue;
                }
                if p != '?' && c != p {
                    continue 'pattern_search;
                }
                // c != ? && c != p && p == ?
                pattern[i] = c;
            }
        }

        return pattern_length as u32;
    }

    unreachable!()
}

#[aoc(day4, part1)]
fn solve_part1(input: &str) -> u32 {
    input.lines().map(|l| {
        let l = l.chars().collect::<Vec<_>>();
        part1_barcode(&l)
    }).sum()
}

#[aoc(day4, part2)]
fn solve_part2(input: &str) -> u32 {
    let input = input.replace('\n', "").chars().collect::<Vec<_>>();
    part1_barcode(&input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    fn test_day4_part1_barcode(#[case] input: &str, #[case] expected: u32) {
        let input = input.chars().collect::<Vec<_>>();

        assert_eq!(part1_barcode(&input), expected);
    }

    #[test]
    fn test_day4_part1() {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        let expected = 16;

        assert_eq!(solve_part1(input), expected);
    }

    #[test]
    fn test_day4_part2() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        let expected = 16;

        assert_eq!(solve_part2(input), expected);
    }
}
