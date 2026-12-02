use std::collections::{HashMap, HashSet};

pub fn part1(input: &str) -> String {
    fn dfs(line: &str, start: usize, options: &HashSet<&str>) -> bool {
        if start == line.len() {
            return true;
        }

        for end in start..line.len() {
            if options.contains(&line[start..=end]) && dfs(line, end + 1, options) {
                return true;
            }
        }

        false
    }

    let lines = input.lines().collect::<Vec<&str>>();
    let mut options = lines[0]
        .split(",")
        .map(|w| w.trim())
        .collect::<HashSet<&str>>();
    let mut cnt = 0;
    for line in &lines[2..] {
        if dfs(*line, 0, &mut options) {
            cnt += 1;
        }
    }
    cnt.to_string()
}

pub fn part2(input: &str) -> String {
    fn dfs<'a>(
        line: &'a str,
        start: usize,
        options: &HashSet<&'a str>,
        seen: &mut HashMap<&'a str, u64>,
    ) -> u64 {
        if start == line.len() {
            return 1;
        }
        if seen.contains_key(&line[start..]) {
            return *seen.get(&line[start..]).unwrap();
        }
        let mut sum: u64 = 0;
        for end in start..line.len() {
            if options.contains(&line[start..=end]) {
                sum += dfs(line, end + 1, options, seen);
            }
        }

        seen.insert(&line[start..], sum);
        sum
    }

    let lines = input.lines().collect::<Vec<&str>>();
    let mut options = lines[0]
        .split(",")
        .map(|w| w.trim())
        .collect::<HashSet<&str>>();
    let mut seen: HashMap<&str, u64> = HashMap::new();
    let mut cnt: u64 = 0;
    for line in &lines[2..] {
        cnt += dfs(line, 0, &options, &mut seen);
    }
    cnt.to_string()
}

pub fn day19() {
    println!("---- 2024 DAY 19 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "r, wr, b, g, bwu, rb, gb, br

brwrr
bggr
gbbr
rrbgbr
ubwu
bwurrg
brgr
bbrgwb
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "6");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "16");
    }
}
