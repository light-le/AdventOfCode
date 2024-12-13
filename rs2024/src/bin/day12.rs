use std::{collections::{HashMap, HashSet}, fs::read_to_string, str::Split};


fn get_same_surrounding_points(this_point: (usize, usize), map: HashMap<(usize, usize), char>) -> HashSet<(usize, usize)> {
    let mut same_surp: HashSet<(usize, usize)> = HashSet::new();
    let (r, c) = this_point;
    
    let this_point_name = *map.get(&this_point).unwrap();

    if r > 0 && map.get(&(r-1, c)).copied().unwrap_or('.') == this_point_name {
        same_surp.insert((r-1, c));
    }

    if map.get(&(r+1, c)).copied().unwrap_or('.') == this_point_name {
        same_surp.insert((r+1, c));
    }

    if c > 0 && map.get(&(r, c-1)).copied().unwrap_or('.') == this_point_name {
        same_surp.insert((r, c-1));
    }

    if map.get(&(r, c+1)).copied().unwrap_or('.') == this_point_name {
        same_surp.insert((r, c+1));
    }

    same_surp
}


fn solve_part1(lines: Split<&str>) -> u32 {
    let mut cost: u32 = 0;    
    let regions = map_regions(lines);
    
    for (_region_label, regs) in regions {
        for region in regs {
            let mut region_perimeter: u32 = 0;
            for (r, c) in region.iter() {
                let mut point_perimeter = 4;
                if *r > 0 && region.contains(&(r-1, *c)) {
                    point_perimeter -= 1;
                }
                if region.contains(&(r+1, *c)) {
                    point_perimeter -= 1;
                }
                if *c > 0 && region.contains(&(*r, c-1)) {
                    point_perimeter -= 1;
                }
                if region.contains(&(*r, c+1)) {
                    point_perimeter -= 1;
                }
                region_perimeter += point_perimeter;
            }
            let region_cost = region.len() as u32 * region_perimeter;
            cost += region_cost;
        }
    }
    
    cost
}

fn map_regions(lines: Split<'_, &str>) -> HashMap<char, Vec<HashSet<(usize, usize)>>> {
    let mut map: HashMap<(usize, usize), char> = HashMap::new();
    for (l, line) in lines.enumerate() {
        for (c, char) in line.chars().enumerate() {
            map.insert((l, c), char);
        }
    }
    let mut discovered: HashSet<(usize, usize)> = HashSet::new();
    let mut regions: HashMap<char, Vec<HashSet<(usize, usize)>>> = HashMap::new();
    for ((r, c), char) in map.iter() {
        if discovered.contains(&(*r, *c)){
            continue;
        }

        let same_name_regions = regions.entry(*char).or_insert(Vec::new());
        let mut this_region: HashSet<(usize, usize)> = HashSet::new();

        let mut frontier: Vec<(usize, usize)> = vec![(*r, *c)];
        while frontier.len() > 0 {
            let this_point = frontier.pop().unwrap();
            discovered.insert(this_point);

            let same_surrouding_points = get_same_surrounding_points(this_point, map.clone());
            this_region.insert(this_point);
            this_region.extend(same_surrouding_points.clone());
            for point in same_surrouding_points {
                if !discovered.contains(&point) {
                    frontier.push(point);
                }
            }
        
        }

        same_name_regions.push(this_region);
        discovered.insert((*r, *c));
    }
    regions
}

fn solve_part2(lines: Split<&str>) -> u32 {
    let mut cost: u32 = 0;    
    let regions = map_regions(lines);

    for (_region_label, regs) in regions {
        for region in regs {
            let mut edge_points: HashSet<(i16, i16, char)> = HashSet::new();
            for (r, c) in region.iter() {
                let ri = *r as i16;
                let ci = *c as i16;
                
                if *r == 0 {
                    edge_points.insert((ri-1, ci, '^'));
                }

                if *c == 0 {
                    edge_points.insert((ri, ci-1, '<'));
                }


                if *r > 0 && !region.contains(&(r-1, *c)) {
                    edge_points.insert((ri-1, ci, '^'));
                }
                if !region.contains(&(r+1, *c)) {
                    edge_points.insert((ri+1, ci, 'v'));
                }
                if *c > 0 && !region.contains(&(*r, c-1)) {
                    edge_points.insert((ri, ci-1, '<'));
                }
                if !region.contains(&(*r, c+1)) {
                    edge_points.insert((ri, ci+1, '>'));
                }
            }


            let mut side_count: u32 = 0;
            let mut discovered: HashSet<(i16, i16, char)> = HashSet::new();
            
            for edge_point in edge_points.iter() {
                if discovered.contains(&edge_point) {
                    continue;
                }

                side_count += 1;
                let mut frontier: Vec<(i16, i16, char)> = vec![*edge_point];

                while frontier.len() > 0 {
                    let this_edge = frontier.pop().unwrap();
                    discovered.insert(this_edge);

                    let (this_r, this_c, this_d) = this_edge;
                    
                    for next_edge in [(this_r-1, this_c, this_d), (this_r+1, this_c, this_d), (this_r, this_c-1, this_d), (this_r, this_c+1, this_d)] {
                        if !discovered.contains(&next_edge) && edge_points.contains(&next_edge) {
                            frontier.push(next_edge);
                        }
                    }
                }
            }
            cost += region.len() as u32 * side_count;
        }
    }

    cost
}

fn main() {
    let day12 = read_to_string("input/day12.txt").expect("could not read file");
    let lines = day12.split("\n");

    println!("Part1 answer is {}", solve_part1(lines.clone()));
    println!("Part2 answer is {}", solve_part2(lines));
}

#[cfg(test)]
mod tests {
    use crate::{solve_part1, solve_part2};

    #[test]
    fn test_abcde() {
        let input = "AAAA\nBBCD\nBBCC\nEEEC";
        assert_eq!(solve_part1(input.split("\n")), 140);
        assert_eq!(solve_part2(input.split("\n")), 80);
    }

    #[test]
    fn test_xo() {
        let input = "OOOOO\nOXOXO\nOOOOO\nOXOXO\nOOOOO";
        assert_eq!(solve_part1(input.split("\n")), 772);
        assert_eq!(solve_part2(input.split("\n")), 436);
    }

    #[test]
    fn test_ricf() {
        let input = "RRRRIICCFF\nRRRRIICCCF\nVVRRRCCFFF\nVVRCCCJFFF\nVVVVCJJCFE\nVVIVCCJJEE\nVVIIICJJEE\nMIIIIIJJEE\nMIIISIJEEE\nMMMISSJEEE";
        assert_eq!(solve_part1(input.split("\n")), 1930);
        assert_eq!(solve_part2(input.split("\n")), 1206);
    }

    #[test]
    fn test_xe() {
        let input = "EEEEE\nEXXXX\nEEEEE\nEXXXX\nEEEEE";
        assert_eq!(solve_part2(input.split("\n")), 236);
    }

    #[test]
    fn test_ab() {
        let input = "AAAAAA\nAAABBA\nAAABBA\nABBAAA\nABBAAA\nAAAAAA";
        assert_eq!(solve_part2(input.split("\n")), 368);
    }
}