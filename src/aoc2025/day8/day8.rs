use std::cmp::{Reverse, min};
use std::collections::{BinaryHeap, HashMap};

use ordered_float::OrderedFloat;

#[derive(Debug)]
struct JunctionBox {
    x: u64,
    y: u64,
    z: u64,
}

impl JunctionBox {
    fn dist(&self, other: &JunctionBox) -> f64 {
        let dist_sq = self.x.abs_diff(other.x).pow(2)
            + self.y.abs_diff(other.y).pow(2)
            + self.z.abs_diff(other.z).pow(2);

        (dist_sq as f64).sqrt()
    }
}

fn find(parents: &Vec<usize>, x: usize) -> usize {
    if parents[x] != x {
        return find(parents, parents[x]);
    }
    x
}

fn union(parents: &mut Vec<usize>, x: usize, y: usize) -> bool {
    let parent_y = find(parents, y);
    let parent_x = find(parents, x);
    parents[parent_y] = parent_x;

    // return true -> we need to make a new connection
    parent_y != parent_x
}

pub fn part1(input: &str) -> String {
    solve1(input, 1000)
}

fn solve1(input: &str, connections: usize) -> String {
    let input = input.split("\n").collect::<Vec<&str>>();
    let input: Vec<Vec<u64>> = input
        .iter()
        .map(|s| (*s).split(",").map(|s2| s2.parse().unwrap()).collect())
        .collect();
    let mut junction_boxes = vec![];
    let mut heap = BinaryHeap::new();
    let mut parents = vec![];
    for xyz in input {
        let junction_box = JunctionBox {
            x: xyz[0],
            y: xyz[1],
            z: xyz[2],
        };
        junction_boxes.push(junction_box);
    }
    for i in 0..junction_boxes.len() {
        parents.push(i);
        for j in (i + 1)..junction_boxes.len() {
            let dist = junction_boxes[i].dist(&junction_boxes[j]);
            heap.push((Reverse(OrderedFloat(dist)), i, j));
        }
    }
    for _ in 0..min(connections, heap.len()) {
        let (_, i, j) = heap.pop().unwrap();
        union(&mut parents, i, j);
    }
    for i in 0..parents.len() {
        parents[i] = find(&parents, i);
    }
    let mut freq = HashMap::new();
    for num in parents {
        *freq.entry(num).or_insert(0 as u64) += 1;
    }
    let mut vals: Vec<u64> = freq.values().cloned().collect();
    vals.sort_by(|a, b| b.cmp(a));

    vals[0..3]
        .iter()
        .copied()
        .reduce(|a, b| a * b)
        .unwrap()
        .to_string()
}

pub fn part2(input: &str) -> String {
    let input = input.split("\n").collect::<Vec<&str>>();
    let input: Vec<Vec<u64>> = input
        .iter()
        .map(|s| (*s).split(",").map(|s2| s2.parse().unwrap()).collect())
        .collect();
    let mut junction_boxes = vec![];
    let mut heap = BinaryHeap::new();
    let mut parents = vec![];
    for xyz in input {
        let junction_box = JunctionBox {
            x: xyz[0],
            y: xyz[1],
            z: xyz[2],
        };
        junction_boxes.push(junction_box);
    }
    for i in 0..junction_boxes.len() {
        parents.push(i);
        for j in (i + 1)..junction_boxes.len() {
            let dist = junction_boxes[i].dist(&junction_boxes[j]);
            heap.push((Reverse(OrderedFloat(dist)), i, j));
        }
    }
    let (mut x1, mut x2) = (0, 0);
    for _ in 0..heap.len() {
        let (_, i, j) = heap.pop().unwrap();
        if union(&mut parents, i, j) {
            x1 = junction_boxes[i].x;
            x2 = junction_boxes[j].x
        }
    }
    (x1 * x2).to_string()
}

pub fn day8() {
    println!("---- 2025 DAY 8 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689";

    #[test]
    fn part1_example() {
        assert_eq!(solve1(EXAMPLE, 10), "40");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "25272");
    }
}
