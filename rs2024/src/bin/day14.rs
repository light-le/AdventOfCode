use std::{collections::{HashMap, HashSet}, fs::read_to_string};

use regex::Regex;

#[derive(Debug)]
struct Robot {
    x: u8,
    y: u8,
    vx: i8,
    vy: i8,
}

impl Robot {

    fn find_p_after(&self, seconds: u32, max_row: u8, max_col: u8) -> (u8, u8) {
        let mut dest_x = (self.x as i32 + (seconds as i32)*(self.vx as i32)) % (max_col as i32);
        let mut dest_y = (self.y as i32 + (seconds as i32)*(self.vy as i32)) % (max_row as i32);

        dest_x += if dest_x < 0 {max_col as i32} else {0};
        dest_y += if dest_y < 0 {max_row as i32} else {0};

        // println!("{} -> {dest_x}, {} -> {dest_y}. {} {}", self.x, self.y, self.vx, self.vy);
        (dest_x as u8, dest_y as u8)
    }
}

fn find_quadrant(x: u8, y: u8, max_row: u8, max_col: u8) -> u8 {
    let midx = max_col / 2;
    let midy = max_row / 2;

    if x < midx {
        if y < midy {
            return 1;
        } else if y > midy {
            return 2;
        } else {
            return 0;
        }
    } else if x > midx {
        if y < midy {
            return 3;
        } else if y > midy {
            return 4;
        } else {
            return 0;
        }
    } else {
        return 0
    }
}


fn parse_robots(lines: &str) -> Vec<Robot> {
    let re = Regex::new(r"p=(\d+),(\d+) v=(-?\d+),(-?\d+)").unwrap();
    let mut robots: Vec<Robot> = Vec::new();
    for (_, [x, y, vx, vy]) in re.captures_iter(lines).map(|c| c.extract()) {
        robots.push(Robot{
            x: x.parse().expect("could not parse x"),
            y: y.parse().expect("could not parse y"),
            vx: vx.parse().expect("could not parse vx"),
            vy: vy.parse().expect("could not parse vy"),
        });
    }

    robots
}

fn solve_part1(robots: Vec<Robot>, max_row: u8, max_col: u8) -> u32 {
    let mut resultp1: u32 = 1;

    let mut quadrant_count: HashMap<u8, u16> = HashMap::new();

    for robot in robots {
        let (dest_x, dest_y) = robot.find_p_after(100, max_row, max_col);
        let quadrant = find_quadrant(dest_x, dest_y, max_row, max_col);

        let qc = quadrant_count.entry(quadrant).or_insert(0);
        *qc += 1;
    }

    for q in 1..5 {
        resultp1 *= quadrant_count.get(&q).copied().unwrap_or(0) as u32;
    }


    resultp1
}

fn print_map(bot_map: HashSet<(u8, u8)>, bot_char: char, max_row: u8, max_col: u8) {
    for row in 0..max_row {
        let mut line = String::new();
        for col in 0..max_col {
            if bot_map.contains(&(row, col)) {
                line.push(bot_char);
            } else {
                line.push(' ');
            }
        }
        println!("{line}");
    }

}

fn solve_part2(robots: Vec<Robot>, max_row: u8, max_col: u8) -> u32 {

    let mut bot_map: HashMap<u32, HashSet<(u8, u8)>> = HashMap::new();
    let mut midx_counts_by_sec: Vec<u32> = Vec::new();
    for sec in 5000..12000 {
        let mut midx_bot_count = 0;
        let mut sec_map: HashSet<(u8, u8)> = HashSet::new();
        for robot in robots.iter() {
            let (dest_x, dest_y) = robot.find_p_after(sec, max_row, max_col);
            if dest_x == max_col / 2{
                midx_bot_count += 1;
            }
            sec_map.insert((dest_x, dest_y));
        }
        midx_counts_by_sec.push(midx_bot_count);

        let new_sec_map = sec_map.clone();
        for (botr, botc) in sec_map.iter() {
            let mut is_good = false;
            for i in -10..10 {
                if (*botc as i8+i) < 0 || !sec_map.contains(&(*botr, (*botc as i8+i) as u8)){
                    is_good = false;
                    break;
                }
                is_good = true;
            }

            if is_good {
                println!("{sec}");
                print_map(new_sec_map, '.', max_row, max_col);
                return sec;
            }
            
        }
    }


    0
}

fn main() {
    let day14 = read_to_string("input/day14.txt").expect("cannot read file");
    let robots = parse_robots(day14.as_str());

    println!("part1 answer is {}", solve_part1(robots, 103, 101));

    let p2robots = parse_robots(day14.as_str());

    println!("part2 answer is {}", solve_part2(p2robots, 103, 101));

}

#[cfg(test)]
mod tests {
    use crate::{parse_robots, solve_part1};

    #[test]
    fn test_part1(){
        let input = "\
p=0,4 v=3,-3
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
        assert_eq!(solve_part1(parse_robots(input), 7, 11), 12);
    }
}