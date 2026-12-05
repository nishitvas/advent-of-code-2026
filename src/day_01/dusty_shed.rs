use crate::common::solution::Part;

use std::cmp::Reverse;
use std::fs;
use std::collections::{BinaryHeap, HashMap};

const ACTUAL_INPUT_FILE: &str = "src/day_01/resources/actual_input.txt";
const DEMO_INPUT_FILE: &str = "src/day_01/resources/demo_input.txt";


pub fn solve(_part: Part, demo: bool) {
    println!("");
    println!("-----------------------");
    println!("Day 01: Dusty Shed");
    println!("-----------------------");
    println!("");

    let mut part1_result = 1;
    let mut part2_result = 1;

    let mut input_file = ACTUAL_INPUT_FILE;
    if demo {
        input_file = DEMO_INPUT_FILE;
    }

    let mut part_id_map: HashMap<i64, i64> = HashMap::new();
    let mut heap_high: BinaryHeap<(i64, i64)> = BinaryHeap::with_capacity(3);
    let mut heap_low: BinaryHeap<Reverse<(i64, i64)>> = BinaryHeap::with_capacity(3);

    let input = fs::read_to_string(input_file).unwrap();
    for part_id in input.lines() {
        *part_id_map.entry(part_id.parse().unwrap()).or_default() += 1;
    }

    for (part_id, count) in part_id_map.into_iter() {
        heap_high.push((count, part_id));
        heap_low.push(Reverse((count, part_id)));
    }

    for _i in 0..3 {
        part1_result *= heap_high.pop().unwrap().1;
        part2_result *= heap_low.pop().unwrap().0.1;
    }

    println!("Part 1: {part1_result}");
    println!("Part 2: {part2_result}");
    println!("-----------------------");
}
