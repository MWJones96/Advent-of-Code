use std::collections::HashMap;

pub fn part1(input: &str) -> String {
    fn dist(from: char, to: char, map: &HashMap<char, u64>) -> u64 {
        let idx_from: u64 = *map.get(&from).unwrap();
        let mut idx_to: u64 = *map.get(&to).unwrap();
        if idx_to <= idx_from {
            idx_to += 6;
        }

        idx_to - idx_from
    }

    let map: HashMap<char, u64> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let mut curr_pos = 'r';
    let mut total_steps: u64 = 0;

    for next_pos in input.trim().chars() {
        total_steps += dist(curr_pos, next_pos, &map);
        curr_pos = next_pos;
    }

    total_steps.to_string()
}

pub fn part2(_input: &str) -> String {
    "not implemented yet".to_string()
}

pub fn day2() {
    println!("---- 2026 DAY 2 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("roygbv"), "11");
        assert_eq!(part1("vbgyor"), "30");
        assert_eq!(part1("vvvvvv"), "35");
    }
}
