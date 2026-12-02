use std::collections::HashMap;

struct Robot {
    row: i16,
    col: i16,

    d_row: i16,
    d_col: i16,
}

fn contains_no_robot_overlap(width: i16, height: i16, robots: &Vec<Robot>) -> bool {
    let mut grid: Vec<Vec<_>> = vec![vec!['.'; width as usize]; height as usize];

    for r in robots {
        if grid[r.row as usize][r.col as usize] == '*' {
            return false;
        }
        grid[r.row as usize][r.col as usize] = '*';
    }

    return true;
}

pub fn part1(input: &str) -> String {
    let mut width = 0;
    let mut height = 0;

    let mut robots: HashMap<(u8, u8), u8> = HashMap::new();
    for line in input.lines() {
        let robot = line.split_once(" ").unwrap();
        let pos = robot.0.split("=").collect::<Vec<_>>()[1];
        let pos: Vec<_> = pos.split(",").map(|c| c.parse::<i16>().unwrap()).collect();
        let (col, row) = (pos[0], pos[1]);
        height = height.max(row + 1);
        width = width.max(col + 1);
    }

    for line in input.lines() {
        let robot = line.split_once(" ").unwrap();
        let pos = robot.0.split("=").collect::<Vec<_>>()[1];
        let pos: Vec<_> = pos.split(",").map(|c| c.parse::<i16>().unwrap()).collect();
        let (mut col, mut row) = (pos[0], pos[1]);

        let v = robot.1.split("=").collect::<Vec<_>>()[1];
        let v: Vec<_> = v.split(",").map(|c| c.parse::<i16>().unwrap()).collect();
        let (d_col, d_row) = (v[0], v[1]);

        for _ in 0..100 {
            row += d_row;
            row = row.rem_euclid(height);

            col += d_col;
            col = col.rem_euclid(width);
        }

        *robots.entry((row as u8, col as u8)).or_default() += 1;
    }

    let mut quad_tl = 0;
    let mut quad_tr = 0;
    let mut quad_bl = 0;
    let mut quad_br = 0;

    for row in 0..height / 2 {
        for col in 0..width / 2 {
            quad_tl += *robots.entry((row as u8, col as u8)).or_default() as u64;
        }
    }

    for row in 0..height / 2 {
        for col in (width / 2 + 1)..width {
            quad_tr += *robots.entry((row as u8, col as u8)).or_default() as u64;
        }
    }

    for row in (height / 2 + 1)..height {
        for col in 0..width / 2 {
            quad_bl += *robots.entry((row as u8, col as u8)).or_default() as u64;
        }
    }

    for row in (height / 2 + 1)..height {
        for col in (width / 2 + 1)..width {
            quad_br += *robots.entry((row as u8, col as u8)).or_default() as u64;
        }
    }

    (quad_tl * quad_tr * quad_bl * quad_br).to_string()
}

pub fn part2(input: &str) -> String {
    let mut width = 0;
    let mut height = 0;

    let mut robots: Vec<Robot> = vec![];
    for line in input.lines() {
        let robot = line.split_once(" ").unwrap();
        let pos = robot.0.split("=").collect::<Vec<_>>()[1];
        let pos: Vec<_> = pos.split(",").map(|c| c.parse::<i16>().unwrap()).collect();
        let (col, row) = (pos[0], pos[1]);

        let v = robot.1.split("=").collect::<Vec<_>>()[1];
        let v: Vec<_> = v.split(",").map(|c| c.parse::<i16>().unwrap()).collect();
        let (d_col, d_row) = (v[0], v[1]);

        robots.push(Robot {
            row,
            col,
            d_row,
            d_col,
        });

        height = height.max(row + 1);
        width = width.max(col + 1);
    }

    let mut seconds = 0;

    while !contains_no_robot_overlap(width, height, &robots) {
        for r in &mut robots {
            r.row += r.d_row;
            r.row = r.row.rem_euclid(height);

            r.col += r.d_col;
            r.col = r.col.rem_euclid(width);
        }
        seconds += 1;
    }

    seconds.to_string()
}

pub fn day14() {
    println!("---- 2024 DAY 14 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "p=0,4 v=3,-3
p=6,3 v=-1,-3
p=10,3 v=-1,2
p=2,0 v=2,-1
p=0,0 v=1,3
p=3,0 v=-2,-2
p=7,6 v=-1,-3
p=3,0 v=-1,-2
p=9,3 v=2,3
p=7,3 v=-1,2
p=2,4 v=2,-3
p=9,5 v=-3,-3";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "12");
    }
}
