use aoc_runner_derive::{aoc, aoc_generator};
use cgmath::{InnerSpace, Vector2, vec2, vec3};
use itertools::Itertools;
use std::collections::{HashMap, HashSet};

type ParsedInput = Vec<Vec<u32>>;

fn get_in_map(
    map: &HashMap<u32, Vec<u32>>,
    adj: &mut u32,
    set: &HashSet<u32>,
    used: &mut HashSet<u32>,
) -> u32 {
    let id = *map[adj]
        .iter()
        .find(|id| !used.contains(id) && set.contains(id))
        .unwrap();
    used.insert(id);
    *adj = id;
    id
}

#[aoc_generator(day6)]
fn input_generator(input: &str) -> ParsedInput {
    let mut map = HashMap::new();

    // get full adjacency list
    for l in input.lines() {
        let mut split = l.split("-");
        let id = split.next().unwrap().parse::<u32>().unwrap();
        let mut connected = split
            .next()
            .unwrap()
            .split(",")
            .map(|n| n.parse::<u32>().unwrap())
            .collect::<Vec<_>>();

        for c in &connected {
            map.entry(*c).or_insert_with(|| Vec::new()).push(id);
        }
        map.entry(id)
            .or_insert_with(|| Vec::new())
            .append(&mut connected);
    }

    let corners = map
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(id, _)| *id)
        .collect::<HashSet<_>>();
    let edges = map
        .iter()
        .filter(|(_, v)| v.len() == 3)
        .map(|(id, _)| *id)
        .collect::<HashSet<_>>();
    let interior = map
        .iter()
        .filter(|(_, v)| v.len() == 4)
        .map(|(id, _)| *id)
        .collect::<HashSet<_>>();

    let num_ids = map.len();
    let side = num_ids.isqrt();
    let mut table = vec![vec![0; side]; side];
    let mut used = HashSet::new();

    // top-left corner
    table[0][0] = *corners.iter().next().unwrap();
    let mut prev = table[0][0];
    used.insert(table[0][0]);

    // first row
    for i in 1..side - 1 {
        table[0][i] = get_in_map(&map, &mut prev, &edges, &mut used);
    }
    // top-right corner
    table[0][side - 1] = get_in_map(&map, &mut prev, &corners, &mut used);
    // rightmost col
    for i in 1..side - 1 {
        table[i][side - 1] = get_in_map(&map, &mut prev, &edges, &mut used);
    }
    // bottom-right corner
    table[side - 1][side - 1] = get_in_map(&map, &mut prev, &corners, &mut used);
    // bottom row
    for i in (1..side - 1).rev() {
        table[side - 1][i] = get_in_map(&map, &mut prev, &edges, &mut used);
    }
    // bottom-left corner
    table[side - 1][0] = get_in_map(&map, &mut prev, &corners, &mut used);
    // leftmost col
    for i in (1..side - 1).rev() {
        table[i][0] = get_in_map(&map, &mut prev, &edges, &mut used);
    }

    // fill in inside
    for (i, j) in (1..side - 1).cartesian_product(1..side - 1) {
        let mut adjacent = Vec::new();
        if table[j - 1][i] != 0 {
            adjacent.push(table[j - 1][i]);
        }
        if table[j + 1][i] != 0 {
            adjacent.push(table[j + 1][i]);
        }
        if table[j][i - 1] != 0 {
            adjacent.push(table[j][i - 1]);
        }
        if table[j][i + 1] != 0 {
            adjacent.push(table[j][i + 1]);
        }

        let mut possible_ids = map[&adjacent[0]].clone();
        possible_ids.retain(|x| !used.contains(x));
        possible_ids.retain(|x| interior.contains(x));
        for id in adjacent.iter().skip(1) {
            possible_ids.retain(|x| map[id].contains(x));
        }

        table[j][i] = possible_ids[0];
        used.insert(possible_ids[0]);
    }

    // for row in &table {
    //     println!("{:?}", row.iter().map(|id| format!("[{id}]")).join(""));
    // }

    table
}

#[aoc(day6, part1)]
fn solve_part1(input: &ParsedInput) -> u32 {
    let side = input.len();
    let middle = side / 2;
    input[middle][middle]
}

#[aoc(day6, part2)]
fn solve_part2(input: &ParsedInput) -> String {
    solve_part2_internal(input, (47, 30), (29, 59), (56, 35), 2026)
}

const fn close_to(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.1
}

fn solve_part2_internal(
    input: &ParsedInput,
    id_1_target: (usize, usize),
    id_2_target: (usize, usize),
    id_3_target: (usize, usize),
    check_id: u32,
) -> String {
    let size = input.len();
    let mut id_1_pos = vec2(0.0, 0.0);
    let mut id_2_pos = vec2(0.0, 0.0);
    let mut id_3_pos = vec2(0.0, 0.0);

    for (i, j) in (0..size).cartesian_product(0..size) {
        let id = input[j][i];
        if id == 1 {
            id_1_pos = vec2(i as f32, j as f32);
        } else if id == 2 {
            id_2_pos = vec2(i as f32, j as f32);
        } else if id == 3 {
            id_3_pos = vec2(i as f32, j as f32);
        }
    }

    let mut vec_1_2 = id_2_pos - id_1_pos;
    let mut vec_2_3 = id_3_pos - id_2_pos;
    let cross = vec3(vec_1_2.x, vec_1_2.y, 0.0)
        .cross(vec3(vec_2_3.x, vec_2_3.y, 0.0))
        .z;

    let id_1_target = vec2(id_1_target.0 as f32, id_1_target.1 as f32);
    let id_2_target = vec2(id_2_target.0 as f32, id_2_target.1 as f32);
    let id_3_target = vec2(id_3_target.0 as f32, id_3_target.1 as f32);
    let target_1_2 = id_2_target - id_1_target;
    let target_2_3 = id_3_target - id_2_target;
    let target_cross = vec3(target_1_2.x, target_1_2.y, 0.0)
        .cross(vec3(target_2_3.x, target_2_3.y, 0.0))
        .z;

    let must_flip = cross.signum() != target_cross.signum();

    if must_flip {
        vec_1_2.x *= -1.0;
        vec_2_3.x *= -1.0;
    }

    let angle = vec_1_2.normalize().dot(target_1_2.normalize());
    let ccw_turns = if close_to(angle, 1.0) {
        0
    } else if close_to(angle, -1.0) {
        2
    } else {
        let rotated_angle = vec2(-vec_1_2.y, vec_1_2.x)
            .normalize()
            .dot(target_1_2.normalize());
        if close_to(rotated_angle, 1.0) { 1 } else { 3 }
    };

    let id_1_pos = if must_flip {
        vec2(-id_1_pos.x, id_1_pos.y)
    } else {
        id_1_pos
    };
    let id_1_pos = match ccw_turns {
        0 => id_1_pos,
        1 => vec2(-id_1_pos.y, id_1_pos.x),
        2 => -id_1_pos,
        3 => vec2(id_1_pos.y, -id_1_pos.x),
        _ => unreachable!(),
    };

    let translation = id_1_target - id_1_pos;

    let check_id_pos = input
        .iter()
        .enumerate()
        .find_map(|(j, l)| {
            l.iter()
                .find_position(|id| **id == check_id)
                .map(|(i, _)| vec2(i as f32, j as f32))
        })
        .unwrap();
    
    let check_id_pos = if must_flip {
        vec2(-check_id_pos.x, check_id_pos.y)
    } else {
        check_id_pos
    };
    let check_id_pos = match ccw_turns {
        0 => check_id_pos,
        1 => vec2(-check_id_pos.y, check_id_pos.x),
        2 => -check_id_pos,
        3 => vec2(check_id_pos.y, -check_id_pos.x),
        _ => unreachable!(),
    };
    let check_id_pos = check_id_pos + translation;
    
    // dbg!(must_flip);
    // dbg!(ccw_turns);
    // dbg!(translation);
    
    let x = check_id_pos.x as u32;
    let y = check_id_pos.y as u32;
    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day6_part1() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        let parsed = input_generator(input);
        let expected = 6;

        assert_eq!(solve_part1(&parsed), expected);
    }

    #[test]
    fn test_day6_part2() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        let parsed = input_generator(input);
        let expected = "12,22";

        assert_eq!(
            solve_part2_internal(&parsed, (11, 20), (10, 22), (12, 20), 7),
            expected
        );
    }
}
