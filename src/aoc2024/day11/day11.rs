use std::collections::HashMap;

pub fn part1(input: &str) -> String {
    let mut stones: Vec<u64> = input
        .split(" ")
        .map(|n| n.parse::<u64>().unwrap())
        .collect();
    for _ in 0..25 {
        let mut new_stones = vec![];
        for stone in stones {
            let stone_str = stone.to_string();
            if stone == 0 {
                new_stones.push(1);
            } else if stone_str.len() % 2 == 0 {
                let first_half = &stone_str[0..stone_str.len() / 2];
                let second_half = &stone_str[stone_str.len() / 2..];
                new_stones.push(first_half.parse::<u64>().unwrap());
                new_stones.push(second_half.parse::<u64>().unwrap());
            } else {
                new_stones.push(stone * 2024);
            }
        }

        stones = new_stones;
    }
    stones.len().to_string()
}

pub fn part2(input: &str) -> String {
    let stones: Vec<u64> = input
        .split(" ")
        .map(|n| n.parse::<u64>().unwrap())
        .collect();
    let mut freq: HashMap<u64, u64> = HashMap::new();
    for stone in stones {
        *freq.entry(stone).or_default() += 1;
    }
    for _ in 0..75 {
        let mut new_freq: HashMap<u64, u64> = HashMap::new();
        for (num, occurrences) in freq {
            let stone_str = num.to_string();
            if num == 0 {
                *new_freq.entry(1).or_default() += occurrences;
            } else if stone_str.len() % 2 == 0 {
                let first_half = &stone_str[0..stone_str.len() / 2];
                let second_half = &stone_str[stone_str.len() / 2..];
                *new_freq
                    .entry(first_half.parse::<u64>().unwrap())
                    .or_default() += occurrences;
                *new_freq
                    .entry(second_half.parse::<u64>().unwrap())
                    .or_default() += occurrences;
            } else {
                *new_freq.entry(num * 2024).or_default() += occurrences;
            }
        }
        freq = new_freq;
    }

    freq.values().sum::<u64>().to_string()
}

pub fn day11() {
    println!("---- 2024 DAY 11 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "125 17";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "55312");
    }
}
