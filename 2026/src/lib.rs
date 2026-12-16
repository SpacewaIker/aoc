use aoc_runner_derive::aoc_lib;

macro_rules! dbg {
    ($($val:expr),+ $(,)?) => {{
        #[cfg(debug_assertions)]
        { std::dbg!($($val),+) }
        #[cfg(not(debug_assertions))]
        { () }
    }};
}   

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;

aoc_lib! { year = 2026 }
