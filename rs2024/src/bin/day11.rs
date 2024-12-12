use std::{collections::HashMap, fs::read_to_string};
use cached::proc_macro::cached;

fn produce_stones(stones: Vec<String>) -> Vec<String> {
    let mut new_stones = Vec::new();

    for stone in stones {
        new_stones.append(&mut produce_stones_from_1_stone(stone));
    }
    new_stones
}

#[cached]
fn produce_stones_from_1_stone(stone: String) -> Vec<String>{
    if stone == "0"{
        return vec![String::from("1")];
    } else if stone.len() % 2 == 0 {
        let midi = stone.len() / 2;
        let stone1 = stone[..midi].to_string();

        let stone2 = stone[midi..].parse::<u64>().expect("could not parse stone").to_string();
        return vec![stone1, stone2];
        
    } else {
        let stone_number: u64 = stone.parse().expect("could not convert to number");
        let new_stone_number = (stone_number*2024).to_string();
        return vec![new_stone_number];
    }
}

fn solve_part1(mut stones: Vec<String>, turns: u8) -> usize {
    for _turn in 0..turns {
        stones = produce_stones(stones);
    }
    stones.len()
}

fn solve_part2(stones: Vec<String>, turns: u8) -> u64 {
    let mut transformations: HashMap<u64, Vec<u64>> = HashMap::new();
    let mut frequencies: HashMap<u64, u64> = HashMap::new();
    for stone in stones {
        let stonu: u64 = stone.parse().expect("cannot convert to u64");
        let count = frequencies.entry(stonu).or_insert(0);
        *count += 1;
    }


    for _turn in 0..turns {
        let mut new_frequencies: HashMap<u64, u64> = HashMap::new();
        for (stone, count) in frequencies {
            if transformations.contains_key(&stone) {
                let new_stones = transformations.get(&stone).unwrap();
                for new_stone in new_stones {
                    *new_frequencies.entry(*new_stone).or_insert(0) += count;
                }
            } else {
                let this_strone = stone.to_string();
                if this_strone.len() % 2 == 0 {
                    let midi = this_strone.len()/2;
                    let left_stone: u64 = this_strone[..midi].parse().expect("could not convert");
                    let right_stone: u64 = this_strone[midi..].parse().expect("could not convert");
                    transformations.insert(stone, vec![left_stone, right_stone]);
                    *new_frequencies.entry(left_stone).or_insert(0) += count;
                    *new_frequencies.entry(right_stone).or_insert(0) += count;
                } else if stone == 0 {
                    transformations.insert(0, vec![1]);
                    *new_frequencies.entry(1).or_insert(0) += count;
                } else {
                    let new_stone = stone*2024;
                    transformations.insert(stone, vec![new_stone]);
                    *new_frequencies.entry(new_stone).or_insert(0) += count;
                }
            }
        }
        frequencies = new_frequencies;
    }
    frequencies.values().sum()
}

fn main() {
    let day11 = read_to_string("input/day11.txt").expect("could not read file");
    let stonestr = day11.split_ascii_whitespace();

    let mut stones: Vec<String> = Vec::new();
    for stone in stonestr{
        stones.push(stone.to_string());
    }

    println!("part1 answer is {}", solve_part1(stones.clone(), 25));
    println!("part2 answer is {}", solve_part2(stones, 75));
    
}

#[cfg(test)]
mod tests {
    use crate::{solve_part1, solve_part2};

    #[test]
    fn test_part1_solver() {
        let sample_stones = vec!["125".to_string(), "17".to_string()];
        assert_eq!(solve_part1(sample_stones.clone(), 6), 22);
        assert_eq!(solve_part1(sample_stones, 25), 55312);
    }
    
    #[test]
    fn test_part2_solver() {
        let sample_stones = vec!["125".to_string(), "17".to_string()];
        assert_eq!(solve_part2(sample_stones.clone(), 25), 55312);
    }
}