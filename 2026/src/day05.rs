use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use std::collections::{HashSet, VecDeque};
use std::fmt::{Display, Formatter};
use std::iter::repeat_n;

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(u8),
    Mult(u8),
    Div(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl Display for Button {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Append(b) => write!(f, "[{b}]"),
            Self::Mult(b) => write!(f, "[*{b}]"),
            Self::Div(b) => write!(f, "[/{b}]"),
            Self::Replace(a, b) => write!(f, "[{a}->{b}]"),
            Self::Octal => write!(f, "[oct]"),
            Self::Backspace => write!(f, "[bksp]"),
        }
    }
}

fn parse_button(input: &str) -> Button {
    if input == "bksp" {
        Button::Backspace
    } else if input == "oct" {
        Button::Octal
    } else if input.starts_with("*") {
        Button::Mult(input.chars().skip(1).next().unwrap().to_digit(10).unwrap() as u8)
    } else if input.starts_with("/") {
        Button::Div(input.chars().skip(1).next().unwrap().to_digit(10).unwrap() as u8)
    } else if input.contains("->") {
        let chars = input.chars().collect::<Vec<_>>();
        Button::Replace(
            chars[0].to_digit(10).unwrap() as u8,
            chars[3].to_digit(10).unwrap() as u8,
        )
    } else {
        Button::Append(input.chars().next().unwrap().to_digit(10).unwrap() as u8)
    }
}

fn fold_digits(digits: &[u8], base: u32) -> u32 {
    let mut multiplier = 1;
    let mut value = 0;
    for digit in digits.iter().rev() {
        value += multiplier * (*digit as u32);
        multiplier *= base;
    }
    value
}

fn get_digits(mut value: u32, base: u32) -> Vec<u8> {
    let mut digits = VecDeque::new();

    while value > 0 {
        digits.push_front((value % base) as u8);
        value /= base;
    }

    digits.into()
}

fn apply_button(current: &mut Vec<u8>, button: &Button) {
    match button {
        Button::Append(n) => {
            current.push(*n);
        }
        Button::Mult(n) => {
            let value = fold_digits(current, 10);
            current.clear();
            current.append(&mut get_digits(value * *n as u32, 10));
        }
        Button::Div(n) => {
            let value = fold_digits(current, 10);
            current.clear();
            current.append(&mut get_digits(value / *n as u32, 10));
        }
        Button::Replace(n1, n2) => {
            if current.is_empty() && *n1 == 0 {
                current.push(*n2);
                return;
            }
            current.iter_mut().for_each(|v| {
                if v == n1 {
                    *v = *n2;
                }
            });
        }
        Button::Octal => {
            let value = fold_digits(current, 10);
            current.clear();
            current.append(&mut get_digits(value, 8))
        }
        Button::Backspace => {
            if !current.is_empty() {
                current.pop();
            }
        }
    }
}

type ParsedInput = Vec<Button>;

#[aoc_generator(day5)]
fn input_generator(input: &str) -> ParsedInput {
    input
        .split_whitespace()
        .map(|s| parse_button(&s[1..s.len() - 1]))
        .collect()
}

#[aoc(day5, part1)]
fn solve_part1(input: &ParsedInput) -> u32 {
    (0..=3)
        .flat_map(|button_presses| {
            // permutations with replacements
            repeat_n(input.iter(), button_presses)
                .multi_cartesian_product()
                .map(|buttons| {
                    let mut number = Vec::new();
                    for button in &buttons {
                        apply_button(&mut number, &button);
                    }
                    let value = fold_digits(&number, 10);

                    (buttons, value)
                })
        })
        .unique_by(|(_, value)| *value)
        // .sorted_unstable_by_key(|(_, value)| *value)
        // .inspect(|(buttons, value)| println!("{value}: {}", buttons.iter().map(|b| b.to_string()).join("")))
        .map(|(_, value)| value)
        .sum()
}

#[aoc(day5, part2)]
fn solve_part2(input: &ParsedInput) -> u32 {
    let mut numbers = HashSet::new();
    let mut value_stack = vec![Vec::new()];

    while let Some(value) = value_stack.pop() {
        for button in input {
            let mut new_value = value.clone();

            apply_button(&mut new_value, &button);

            let new_value_folded = fold_digits(&new_value, 10);

            if new_value.len() > 4 || numbers.contains(&new_value_folded) {
                continue;
            }

            numbers.insert(new_value_folded);
            value_stack.push(new_value);
        }
    }

    numbers.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(vec![], Button::Append(1), vec![1])]
    #[case(vec![1, 2], Button::Mult(2), vec![2, 4])]
    #[case(vec![1, 2], Button::Div(2), vec![6])]
    #[case(vec![1, 2], Button::Replace(1, 3), vec![3, 2])]
    #[case(vec![1, 2], Button::Octal, vec![1, 4])]
    #[case(vec![1, 2], Button::Backspace, vec![1])]
    fn test_buttons(#[case] mut start: Vec<u8>, #[case] button: Button, #[case] expected: Vec<u8>) {
        apply_button(&mut start, &button);
        assert_eq!(start, expected);
    }

    #[test]
    fn test_day5_part1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let parsed = input_generator(input);
        let expected = 4268;

        assert_eq!(solve_part1(&parsed), expected);
    }

    #[test]
    fn test_day5_part2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let parsed = input_generator(input);
        let expected = 35332647;

        assert_eq!(solve_part2(&parsed), expected);
    }
}
