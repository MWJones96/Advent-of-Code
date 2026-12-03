use std::collections::HashMap;

fn get_freq_list(input: &str) -> Vec<(u64, usize)> {
    let mut freq: HashMap<u64, usize> = HashMap::new();
    for line in input.lines() {
        *freq.entry(line.trim().parse::<u64>().unwrap()).or_insert(0) += 1;
    }

    let mut freq: Vec<(u64, usize)> = freq.into_iter().collect();
    freq
}

pub fn part1(input: &str) -> String {
    let mut freq = get_freq_list(input);
    freq.sort_by_key(|&(_, v)| std::cmp::Reverse(v));

    (freq[0].0 * freq[1].0 * freq[2].0).to_string()
}

pub fn part2(input: &str) -> String {
    let mut freq = get_freq_list(input);
    freq.sort_by_key(|&(_, v)| v);

    (freq[0].0 * freq[1].0 * freq[2].0).to_string()
}

pub fn day1() {
    println!("---- 2026 DAY 1 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "57\n\
            57\n\
            55\n\
            57\n\
            76\n\
            78\n\
            57\n\
            45\n\
            43\n\
            78\n\
            43\n\
            76\n\
            43\n\
            78\n\
            57\n\
            45\n\
            57\n\
            76\n\
            43\n\
            43\n\
            76\n";

        assert_eq!(part1(input), "186276")
    }

    #[test]
    fn test_part2() {
        let input = "57\n\
            57\n\
            55\n\
            57\n\
            76\n\
            78\n\
            57\n\
            45\n\
            43\n\
            78\n\
            43\n\
            76\n\
            43\n\
            78\n\
            57\n\
            45\n\
            57\n\
            76\n\
            43\n\
            43\n\
            76\n";

        assert_eq!(part2(input), "193050")
    }
}
