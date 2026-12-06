//! Day 2: https://adventofcode.com/2026/day/2
//! Problem statement: puzzles/day02.md

use std::collections::HashMap;

pub fn create_mapping_distances(waypoints: Option<&str>) -> HashMap<(char, char), usize> {
    let way2points = waypoints.unwrap_or("roygbv").repeat(2);
    let bytes = way2points.as_bytes();
    
    let mut distances: HashMap<(char, char), usize> = HashMap::new();

    for i in 0..bytes.len() {
        for j in (i+1)..bytes.len() {
            let key = (bytes[i] as char, bytes[j] as char);
            if !distances.contains_key(&key) {
                distances.insert(key, j-i);
            }
        }
    }
    
    distances
}



pub fn part1(input: &str) -> String {
    let distances = create_mapping_distances(None);
    let waypoints = format!("r{}", input);
    // println!("{}", waypoints);
    let mut total: usize = 0;

    let bytes = waypoints.as_bytes();

    for p in 1..bytes.len() {
        let distance = distances.get(&(bytes[p-1] as char, bytes[p] as char)).copied().unwrap_or(0);
        // println!("{}", distance);
        total += distance;
    }
    total.to_string()
}

pub fn part2(input: &str) -> String {
    let weights: HashMap<char, u8> = HashMap::from([
        ('o', 1), ('y', 2), ('g', 3),
        ('b', 4), ('v', 5),('r', 6)
    ]);
    // println!("{:?}", input);
        
    let mut waypoints: Vec<(char, u8)> = input.trim().chars().into_iter().map(|p| (p, weights.get(&p).unwrap().clone())).collect();
    waypoints.sort_by(|a, b| b.1.cmp(&a.1));
    let sorted: String = waypoints.iter().map(|(p, _w)| p).copied().collect();

    part1(&sorted)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the problem statement here.
    const EXAMPLE: &str = "\
";

    #[test]
    fn part1_example() {
        assert_eq!(part1("obbvb"), "16");
        assert_eq!(part1("roygbv"), "11");
        assert_eq!(part1("vbgyor"), "30");
        assert_eq!(part1("vvvvvv"), "35");
        assert_eq!(part1("rvgyyyoooo"), "55");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2("rybryb"), "32");
        assert_eq!(part2("vrvbvg"), "33");
        assert_eq!(part2("groovyyoyo"), "55");
        assert_eq!(part2("roygbvroygbvroygbv"), "103");
    }
}
