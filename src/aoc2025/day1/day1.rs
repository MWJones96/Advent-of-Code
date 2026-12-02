pub fn part1(input: &str) -> String {
    let mut state: i32 = 50;
    let mut password: u32 = 0;

    for line in input.lines() {
        let (side, num) = line.split_at(1);
        let num: i32 = num.parse::<i32>().ok().expect("Expected a number");
        match side {
            "L" => {
                state = (state - num) % 100;
            }
            "R" => {
                state = (state + num) % 100;
            }
            _ => panic!("Invalid input"),
        }
        if state == 0 {
            password += 1;
        }
    }

    password.to_string()
}

pub fn part2(input: &str) -> String {
    let mut state: i32 = 50;
    let mut password: u32 = 0;

    for line in input.lines() {
        let (side, num) = line.split_at(1);
        let num: u32 = num.parse::<u32>().ok().expect("Expected a number");
        match side {
            "L" => {
                for _ in 0..num {
                    state = (state - 1) % 100;
                    if state == 0 {
                        password += 1
                    }
                }
            }
            "R" => {
                for _ in 0..num {
                    state = (state + 1) % 100;
                    if state == 0 {
                        password += 1
                    }
                }
            }
            _ => panic!("Invalid input"),
        }
    }

    password.to_string()
}

pub fn day1() {
    println!("---- 2025 DAY 1 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "3");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "6");
    }
}
