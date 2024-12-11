use std::{collections::{HashMap, HashSet}, fs::read_to_string};


fn possible_surrounding_points(
    map: &HashMap<u8, HashSet<(usize, usize)>>,
    current: &(usize, usize),
    current_level: u8,
    max_row: usize, max_col: usize,
) -> Vec<(usize, usize)> {
    let mut possible_points = Vec::new();
    
    let (current_r, current_c) = current;
    let next_level = current_level + 1;
    if *current_r > 0 && map.get(&next_level).unwrap().contains(&(current_r-1, *current_c)){
        possible_points.push((current_r-1, *current_c));
    }
    if *current_r < (max_row-1)  && map.get(&next_level).unwrap().contains(&(current_r+1, *current_c)){
        possible_points.push((current_r+1, *current_c));
    }
    if *current_c > 0 && map.get(&next_level).unwrap().contains(&(*current_r, current_c-1)){
        possible_points.push((*current_r, current_c-1));
    }
    if *current_c < max_col-1 && map.get(&next_level).unwrap().contains(&(*current_r, current_c+1)){
        possible_points.push((*current_r, current_c+1));
    }

    possible_points
}

fn recursive_path_finding(
    map: &HashMap<u8, HashSet<(usize, usize)>>,
    current: &(usize, usize),
    current_level: u8,
    max_row: usize, max_col: usize,
) -> HashSet<(usize, usize)> {
    let mut found: HashSet<(usize, usize)> = HashSet::new();
    if current_level == 9 {
        return HashSet::from([*current])
    }

    for point in possible_surrounding_points(map, current, current_level, max_row, max_col){
        for nine_path in recursive_path_finding(map, &point, current_level+1, max_row, max_col){
            found.insert(nine_path);
        }
    }
    found
}


fn find_paths_from_0_to_9(
    map: &HashMap<u8, HashSet<(usize, usize)>>,
    current: &(usize, usize),
    max_row: usize, max_col: usize,
) -> u16 {
    recursive_path_finding(map, current, 0, max_row, max_col).len() as u16
}

fn solve_part1(lines: &[&str]) -> u16 {
    let mut trail_scores: u16 = 0;

    let mut map: HashMap<u8, HashSet<(usize, usize)>> = HashMap::new();
    let max_row = lines.len();
    let max_col = lines[0].len();

    for (l, line) in lines.iter().enumerate() {
        for (c, char) in line.chars().enumerate() {
            let level: u8 = char.to_digit(10).expect("could not convert char to digit") as u8;
            map.entry(level).or_insert(HashSet::new()).insert((l, c));
        }
    }
    for zero in map.get(&0).unwrap() {
        trail_scores += find_paths_from_0_to_9(&map, zero, max_row, max_col);
    }

    trail_scores
}

fn count_paths_to_9(
    map: &HashMap<u8, HashSet<(usize, usize)>>,
    current: &(usize, usize),
    current_level: u8,
    max_row: usize, max_col: usize,
) -> u32 {
    if current_level == 9 {
        return 1
    }
    let mut found: u32 = 0;
    for point in possible_surrounding_points(map, current, current_level, max_row, max_col) {
        found += count_paths_to_9(map, &point, current_level+1, max_row, max_col);
    }
    found
}

fn solve_part2(lines: &[&str]) -> u32 {
    let mut trail_scores: u32 = 0;

    let mut map: HashMap<u8, HashSet<(usize, usize)>> = HashMap::new();
    let max_row = lines.len();
    let max_col = lines[0].len();

    for (l, line) in lines.iter().enumerate() {
        for (c, char) in line.chars().enumerate() {
            let level: u8 = char.to_digit(10).expect("could not convert char to digit") as u8;
            map.entry(level).or_insert(HashSet::new()).insert((l, c));
        }
    }

    for zero in map.get(&0).unwrap() {
        trail_scores += count_paths_to_9(&map, zero, 0, max_row,  max_col);
    }

    trail_scores
}

fn main() {
    let day10 = read_to_string("input/day10.txt").expect("could not read file");
    let lines: Vec<&str> = day10.split("\n").collect();

    println!("part1 answer is {}", {solve_part1(&lines)});
    println!("part2 answer is {}", {solve_part2(&lines)});
}

#[cfg(test)]
mod tests {
    use crate::{solve_part1, solve_part2};

    #[test]
    fn test_part1() {
        let p1_result = solve_part1(&vec![
            "89010123",
            "78121874",
            "87430965",
            "96549874",
            "45678903",
            "32019012",
            "01329801",
            "10456732",
        ]);
        assert_eq!(p1_result, 36);
    }

    #[test]
    fn test_part2() {
        let p1_result = solve_part2(&vec![
            "89010123",
            "78121874",
            "87430965",
            "96549874",
            "45678903",
            "32019012",
            "01329801",
            "10456732",
        ]);
        assert_eq!(p1_result, 81);
    }
}