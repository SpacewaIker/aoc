use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use std::collections::HashMap;
use winnow::ascii::{alpha1, dec_int};
use winnow::combinator::{alt, preceded, separated_pair};
use winnow::{Parser, Result};
use z3::Solver;
use z3::ast::Real;

type ParsedInput = HashMap<String, Vec<String>>;

#[aoc_generator(day7)]
fn input_generator(input: &str) -> ParsedInput {
    let mut map = HashMap::new();

    for line in input.lines() {
        let mut split = line.split_whitespace();
        let label = split.next().unwrap().to_owned();
        let desc = split.join(" ").replace("+0", "0").replace("-0", "0");

        map.entry(label).or_insert_with(Vec::new).push(desc);
    }

    map
}

#[derive(Debug, PartialEq, Eq)]
enum Description {
    Position(i32, i32),
    Offset(String, i32, i32),
    Between(String, String),
}

fn parse_desc_position(input: &mut &str) -> Result<Description> {
    preceded("is at ", separated_pair(dec_int, ",", dec_int))
        .parse_next(input)
        .map(|(x, y)| Description::Position(x, y))
}

fn parse_desc_offset(input: &mut &str) -> Result<Description> {
    (
        preceded("is ", separated_pair(dec_int, ",", dec_int)),
        preceded(" from ", alpha1),
    )
        .parse_next(input)
        .map(|((x, y), label)| Description::Offset(label.to_owned(), x, y))
}

fn parse_desc_between(input: &mut &str) -> Result<Description> {
    preceded("is between ", separated_pair(alpha1, " and ", alpha1))
        .parse_next(input)
        .map(|(l1, l2)| Description::Between(l1.to_owned(), l2.to_owned()))
}

fn parse_description(input: &mut &str) -> Result<Description> {
    alt((parse_desc_position, parse_desc_offset, parse_desc_between)).parse_next(input)
}

fn compute_position(
    map: &HashMap<String, Vec<String>>,
    cache: &mut HashMap<String, (i32, i32)>,
    label: String,
) -> (i32, i32) {
    if let Some(pos) = cache.get(&label) {
        return *pos;
    }

    let description = parse_description(&mut map[&label][0].as_ref()).unwrap();

    let result = match description {
        Description::Position(x, y) => (x, y),
        Description::Offset(label, x, y) => {
            let pos = compute_position(map, cache, label);
            (pos.0 + x, pos.1 + y)
        }
        Description::Between(label1, label2) => {
            let pos1 = compute_position(map, cache, label1);
            let pos2 = compute_position(map, cache, label2);
            ((pos1.0 + pos2.0) / 2, (pos1.1 + pos2.1) / 2)
        }
    };

    cache.insert(label, result);

    result
}

#[aoc(day7, part1)]
fn solve_part1(input: &ParsedInput) -> String {
    let mut cache = HashMap::new();

    let (x, y) = compute_position(input, &mut cache, String::from("SHOVEL"));
    format!("{x},{y}")
}

#[aoc(day7, part2)]
fn solve_part2(input: &ParsedInput) -> String {
    let mut labels = HashMap::new();
    let solver = Solver::new();
    let get = |m: &mut HashMap<String, (Real, Real)>, l: &str| {
        if !m.contains_key(l) {
            let x = format!("{l}_x");
            let y = format!("{l}_y");
            m.insert(l.to_owned(), (Real::fresh_const(&x), Real::fresh_const(&y)));
        }
        m[l].clone()
    };

    for (label, descriptions) in input {
        let (label_x, label_y) = get(&mut labels, label);

        for description in descriptions {
            let description = parse_description(&mut description.as_ref()).unwrap();

            match description {
                Description::Position(x, y) => {
                    solver.assert(label_x.eq(Real::from_rational(x as i64, 1)));
                    solver.assert(label_y.eq(Real::from_rational(y as i64, 1)));
                }
                Description::Offset(other, x, y) => {
                    let (other_x, other_y) = get(&mut labels, &other);

                    solver.assert(label_x.eq(other_x + Real::from_rational(x as i64, 1)));
                    solver.assert(label_y.eq(other_y + Real::from_rational(y as i64, 1)));
                }
                Description::Between(label1, label2) => {
                    let (label1_x, label1_y) = get(&mut labels, &label1);
                    let (label2_x, label2_y) = get(&mut labels, &label2);

                    solver
                        .assert(label_x.eq(label1_x * Real::from_rational(1, 2)
                            + label2_x * Real::from_rational(1, 2)));
                    solver
                        .assert(label_y.eq(label1_y * Real::from_rational(1, 2)
                            + label2_y * Real::from_rational(1, 2)));
                }
            }
        }
    }

    let (x_x, x_y) = labels.get("X").unwrap();
    let result = solver
        .solutions([x_x, x_y], false)
        .next()
        .unwrap()
        .into_iter()
        .map(|i| i.as_rational().unwrap().0 as u32)
        .collect::<Vec<_>>();
    let x = result[0];
    let y = result[1];
    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("is at 10606,13707", Description::Position(10606, 13707))]
    #[case("is +17,-161 from A", Description::Offset(String::from("A"), 17, -161))]
    #[case("is -91,+60 from D", Description::Offset(String::from("D"), -91, 60))]
    #[case("is at 10379,13888", Description::Position(10379, 13888))]
    #[case("is 0,0 from H", Description::Offset(String::from("H"), 0, 0))]
    #[case(
        "is between F and C",
        Description::Between(String::from("F"), String::from("C"))
    )]
    fn test_description_parsing(#[case] mut input: &str, #[case] expected: Description) {
        let result = parse_description(&mut input);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), expected);
    }

    #[test]
    fn test_day7_part1() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        let parsed = input_generator(input);
        let expected = "10185,13797";

        assert_eq!(solve_part1(&parsed), expected);
    }

    #[test]
    fn test_day7_part2() {
        // A CDE
        // A XDE
        let input = "A is at 0,0
E is at 4,0
D is between C and E
D is between X and E
C is between A and E";

        let parsed = input_generator(input);
        let expected = "2,0";

        assert_eq!(solve_part2(&parsed), expected);
    }

    #[test]
    fn test_day7_part2_2() {
        let input = "A is at 0,0
B is at 10,0
X is between A and B
Y is between C and D";

        let parsed = input_generator(input);
        let expected = "5,0";

        assert_eq!(solve_part2(&parsed), expected);
    }
}
