use regex::Regex;

pub fn part1(input: &str) -> String {
    let re = Regex::new(r"mul\(\d+\,\d+\)").unwrap();
    let mut sum: u64 = 0;
    for line in input.lines() {
        for capture in re.find_iter(line) {
            let str = &capture.as_str()[4..capture.len() - 1];
            let (x, y) = str.split_once(",").unwrap();

            sum += x.parse::<u64>().unwrap() * y.parse::<u64>().unwrap();
        }
    }

    sum.to_string()
}

pub fn part2(input: &str) -> String {
    #[derive(Debug)]
    enum Event {
        Do,
        DoNot,
        Mul(u64),
    }

    let re_mul = Regex::new(r"mul\(\d+\,\d+\)").unwrap();
    let re_do = Regex::new(r"do\(\)").unwrap();
    let re_dont = Regex::new(r"don\'t\(\)").unwrap();

    let mut events: Vec<(usize, Event)> = vec![];
    let mut sum: u64 = 0;
    let mut line_off: usize = 0;
    for line in input.lines() {
        for capture in re_mul.find_iter(line) {
            let str = &capture.as_str()[4..capture.len() - 1];
            let (x, y) = str.split_once(",").unwrap();

            events.push((
                line_off + capture.start(),
                Event::Mul(x.parse::<u64>().unwrap() * y.parse::<u64>().unwrap()),
            ));
        }
        for capture in re_dont.find_iter(line) {
            events.push((line_off + capture.start(), Event::DoNot));
        }
        for capture in re_do.find_iter(line) {
            events.push((line_off + capture.start(), Event::Do));
        }
        line_off += line.len();
    }

    events.sort_by_key(|key| key.0);
    let mut enabled = true;
    for (_, event) in events {
        match event {
            Event::Do => enabled = true,
            Event::DoNot => enabled = false,
            Event::Mul(mult) => {
                if enabled {
                    sum += mult;
                }
            }
        }
    }

    sum.to_string()
}

pub fn day3() {
    println!("---- 2024 DAY 3 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "161");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "48");
    }
}
