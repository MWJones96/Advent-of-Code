use std::collections::HashMap;

fn dp<'a>(
    start: &'a str,
    seen: &mut HashMap<&'a str, u32>,
    graph: &HashMap<&'a str, Vec<&'a str>>,
) -> u32 {
    if start == "out" {
        return 1;
    }

    if seen.contains_key(start) {
        return *seen.get(start).unwrap();
    }

    let sum: Vec<u32> = graph
        .get(start)
        .unwrap()
        .iter()
        .map(|n| dp(*n, seen, graph))
        .collect();
    let sum: u32 = sum.iter().sum();
    seen.insert(start, sum);

    sum
}

fn dp2<'a>(
    start: &'a str,
    need_fft: bool,
    need_dac: bool,
    seen: &mut HashMap<(&'a str, bool, bool), u64>,
    graph: &HashMap<&'a str, Vec<&'a str>>,
) -> u64 {
    if start == "out" {
        if !need_fft && !need_dac {
            return 1;
        }
        return 0;
    }
    if seen.contains_key(&(start, need_fft, need_dac)) {
        return *seen.get(&(start, need_fft, need_dac)).unwrap();
    }
    let sum: Vec<u64> = graph
        .get(start)
        .unwrap()
        .iter()
        .map(|n| {
            dp2(
                *n,
                if start == "fft" { false } else { need_fft },
                if start == "dac" { false } else { need_dac },
                seen,
                graph,
            )
        })
        .collect();
    let sum: u64 = sum.iter().sum();
    seen.insert((start, need_fft, need_dac), sum);

    sum
}

pub fn part1(input: &str) -> String {
    let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in input.lines() {
        let (node, next) = line.split_once(':').unwrap();
        let next = next.trim();
        let next: Vec<_> = next.split_whitespace().collect();
        graph.insert(node, next);
    }
    let mut seen = HashMap::new();
    dp("you", &mut seen, &graph).to_string()
}

pub fn part2(input: &str) -> String {
    let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in input.lines() {
        let (node, next) = line.split_once(':').unwrap();
        let next = next.trim();
        let next: Vec<_> = next.split_whitespace().collect();
        graph.insert(node, next);
    }
    let mut seen: HashMap<(&str, bool, bool), u64> = HashMap::new();

    dp2("svr", true, true, &mut seen, &graph).to_string()
}

pub fn day11() {
    println!("---- 2025 DAY 11 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out";

    const EXAMPLE2: &str = "svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "5");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE2), "2");
    }
}
