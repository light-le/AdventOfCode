use std::{cmp, collections::{HashMap, HashSet}, fs::read_to_string};

use itertools::Itertools;

fn main() {
    let day8 = read_to_string("input/day8.txt").expect("could not read file");
    let lines = day8.split("\n");

    let mut antennas: HashMap<char, Vec<(i16, i16)>> = HashMap::new();

    let mut max_col: i16 = 0;
    let mut max_row: i16 = 0;
    for (l, line) in lines.enumerate() {
        for (c, char) in line.chars().enumerate() {
            if char != '.' {
                let antenna = antennas.entry(char).or_insert(Vec::new());
                (*antenna).push((l as i16, c as i16));
            }
            max_col = cmp::max(max_col, c as i16);
        }
        max_row = l as i16;
    }
    println!("{antennas:?}");
    println!("{max_row} {max_col}");
    
    let mut antinodesp1: HashSet<(i16, i16)> = HashSet::new();
    let mut antinodesp2: HashSet<(i16, i16)> = HashSet::new();
    for (_antenna_freq, antenna_positions) in antennas {
        for (antpos1, antpos2) in antenna_positions.iter().tuple_combinations() {
            let drow = antpos2.0-antpos1.0;
            let dcol = antpos2.1-antpos1.1;
            
            // part 1
            let antinode_pred1 = (antpos1.0 - drow, antpos1.1 - dcol);
            if 0<=antinode_pred1.0 && antinode_pred1.0<=max_row && 0<=antinode_pred1.1 && antinode_pred1.1<=max_col {
                antinodesp1.insert(antinode_pred1);
            }
            
            let antinode_pred2 = (antpos2.0 + drow, antpos2.1 + dcol);
            if 0<=antinode_pred2.0 && antinode_pred2.0<=max_row && 0<=antinode_pred2.1 && antinode_pred2.1<=max_col {
                antinodesp1.insert(antinode_pred2);
            }

            if drow % 3 == 0 && dcol % 3 == 0 {
                antinodesp1.insert((antinode_pred1.0 + drow/3, antinode_pred1.1 + dcol/3));
                antinodesp1.insert((antinode_pred1.0 + 2*drow/3, antinode_pred1.1 + 2*dcol/3));
            }

            // part 2
            for pred_r in 0..max_row+1 {
                for pred_c in 0..max_col+1 {
                    let drow2 = pred_r - antpos1.0;
                    let dcol2 = pred_c - antpos1.1;

                    if (drow*dcol2) == (dcol*drow2) {
                        antinodesp2.insert((pred_r, pred_c));
                    }
                }
            }
        }
    }

    println!("part1 answer is {}", antinodesp1.len());
    println!("part2 answer is {}", antinodesp2.len());
}