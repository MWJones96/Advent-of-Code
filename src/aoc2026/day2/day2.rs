use std::collections::HashMap;

fn dist(from: char, to: char, map: &HashMap<char, u64>) -> u64 {
    let idx_from: u64 = *map.get(&from).unwrap();
    let mut idx_to: u64 = *map.get(&to).unwrap();
    if idx_to <= idx_from {
        idx_to += 6;
    }

    idx_to - idx_from
}

pub fn part1(input: &str) -> String {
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

pub fn part2(input: &str) -> String {
    let mut steps: u64 = 0;
    let mut map: HashMap<char, u64> = HashMap::new();
    let pos_map: HashMap<char, u64> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let mut curr = 'r';
    for ch in input.chars() {
        *map.entry(ch).or_insert(0) += 1;
    }

    for letter in vec!['r', 'v', 'b', 'g', 'y', 'o'] {
        if let Some(&count) = map.get(&letter) {
            let dist = dist(curr, letter, &pos_map);
            steps += dist + (count - 1) * 6;
            curr = letter;
        }
    }

    steps.to_string()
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

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb"), "32");
        assert_eq!(part2("vrvbvg"), "33");
        assert_eq!(part2("groovyyoyo"), "55");
        assert_eq!(part2("roygbvroygbvroygbv"), "103");
    }
}
