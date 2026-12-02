use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub fn part1(input: &str) -> String {
    let mut total_distance: u64 = 0;
    let mut l_heap = BinaryHeap::new();
    let mut r_heap = BinaryHeap::new();
    for line in input.lines() {
        if let Some(v) = line.split_once(" ") {
            let l = v.0.trim().parse::<u32>().unwrap();
            let r = v.1.trim().parse::<u32>().unwrap();
            l_heap.push(Reverse(l));
            r_heap.push(Reverse(r));
        }
    }

    while let (Some(l), Some(r)) = (l_heap.pop(), r_heap.pop()) {
        total_distance += l.0.abs_diff(r.0) as u64;
    }
    total_distance.to_string()
}

pub fn part2(input: &str) -> String {
    let mut right_freq = HashMap::new();
    let mut sim_score: u64 = 0;
    let mut left_nums = vec![];
    for line in input.lines() {
        if let Some(v) = line.split_once(" ") {
            let l = v.0.trim().parse::<u32>().unwrap();
            left_nums.push(l);
            let r = v.1.trim().parse::<u32>().unwrap();
            let val = right_freq.entry(r).or_insert(0);
            *val += 1;
        }
    }

    for num in left_nums {
        sim_score += num as u64 * right_freq.get(&num).unwrap_or(&0);
    }

    sim_score.to_string()
}

pub fn day1() {
    println!("---- 2024 DAY 1 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "3   4
4   3
2   5
1   3
3   9
3   3";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "11");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "31");
    }
}
