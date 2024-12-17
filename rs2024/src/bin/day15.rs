use std::{collections::HashSet, fs::read_to_string};

#[derive(PartialEq, Eq, Hash, Clone, Debug)]
struct Point {
    row: usize,
    col: usize,
}

fn solve_part1(botpos: Point, wall_map: &HashSet<Point>, mut box_map: HashSet<Point>, seq_text: &str) -> u32 {
    let mut botr = botpos.row;
    let mut botc = botpos.col;

    let mut boxes_in_the_way: HashSet<Point> = HashSet::new();
    for dir in seq_text.replace("\n", "").chars() {
        if dir == '^' {
            for r in (0..botr).rev() {
                if wall_map.contains(&Point{row: r, col: botc}) {
                    break;
                } else if box_map.remove(&Point{row: r, col: botc}) {
                    boxes_in_the_way.insert(Point{row: r, col: botc});
                } else {
                    for mut abox in boxes_in_the_way.drain() {
                        abox.row -= 1;
                        box_map.insert(abox);
                    }
                    botr -= 1;
                    break;
                }
            }
        } else if dir == '>' {
            for c in (botc+1)..100 {
                if wall_map.contains(&Point{row: botr, col: c}) {
                    break;
                } else if box_map.remove(&Point{row: botr, col: c}) {
                    boxes_in_the_way.insert(Point{row: botr, col: c});
                } else {
                    for mut abox in boxes_in_the_way.drain() {
                        abox.col += 1;
                        box_map.insert(abox);
                    }
                    botc += 1;
                    break;
                }
            }
        } else if dir == 'v' {
            for r in (botr+1)..100 {
                if wall_map.contains(&Point{row: r, col: botc}) {
                    break;
                } else if box_map.remove(&Point{row: r, col: botc}) {
                    boxes_in_the_way.insert(Point{row: r, col: botc});
                } else {
                    for mut abox in boxes_in_the_way.drain() {
                        abox.row += 1;
                        box_map.insert(abox);
                    }
                    botr += 1;
                    break;
                }
            }
        } else if  dir == '<' {
            for c in (0..botc).rev() {
                if wall_map.contains(&Point{row: botr, col: c}) {
                    break;
                } else if box_map.remove(&Point{row: botr, col: c}) {
                    boxes_in_the_way.insert(Point{row: botr, col: c});
                } else {
                    for mut abox in boxes_in_the_way.drain() {
                        abox.col -= 1;
                        box_map.insert(abox);
                    }
                    botc -= 1;
                    break;
                }
            }
            
        } else {
            panic!("what is this dir {dir}?");
        }
        for abox in boxes_in_the_way.drain() {
            box_map.insert(abox);
        }
    }
    let mut result: u32 = 0;
    for abox in box_map {
        result += abox.col as u32 + 100*(abox.row as u32);
    }
    result
}

fn solve_part2(botpos: Point, wall_map: &HashSet<Point>, mut box_map: HashSet<Point>, seq_text: &str) -> u32 {
    let mut botr = botpos.row;
    let mut botc = botpos.col;

    let mut boxes_in_the_way: HashSet<Point> = HashSet::new();
    for dir in seq_text.replace("\n", "").chars() {
        if dir == '>' || dir == '<' {
            let mut c = if dir == '>' { botc + 1 } else { botc - 1 };
            loop {
                if wall_map.contains(&Point { row: botr, col: c }) {
                    for abox in boxes_in_the_way.drain() {
                        box_map.insert(abox);
                    }
                    break;
                } else if box_map.remove(&Point { row: botr, col: c }) {
                    boxes_in_the_way.insert(Point{ row: botr, col: c});
                    c += if dir == '>' { 2 } else { panic!("this cannot happen {botr} {c}") };
                } else if box_map.remove(&Point { row: botr, col: c-1 }){
                    boxes_in_the_way.insert(Point{row: botr, col: c-1});
                    c -= if dir == '<' {2} else { panic!("this could not happen {botr} {c}")};
                } else {
                    for mut abox in boxes_in_the_way.drain() {
                        abox.col = if dir == '>' {abox.col+1} else {abox.col-1};
                        box_map.insert(abox);
                    }
                    botc = if dir == '>' {botc + 1} else {botc - 1};
                    break;
                }
            }
        } else if dir == '^' || dir == 'v' {
            let r = if dir == '^' {botr - 1} else {botr + 1};
            let mut frontier: Vec<Point> = Vec::new();
            
            if wall_map.contains(&Point { row: r, col: botc }) {
                continue;
            } else if box_map.remove(&Point { row: r, col: botc }) {
                boxes_in_the_way.insert(Point { row: r, col: botc });
                frontier.push(Point{ row: r, col: botc});
            } else if box_map.remove(&Point {row: r, col: botc-1}) {
                boxes_in_the_way.insert(Point { row: r, col: botc-1});
                frontier.push(Point{ row: r, col: botc-1});
            } else {
                botr = r;
                continue;
            }

            while frontier.len() > 0 {
                let this_box = frontier.pop().unwrap();
                let next_r = if dir == '^' {this_box.row - 1} else {this_box.row + 1};
                if wall_map.contains(&Point { row: next_r, col: this_box.col }) || wall_map.contains(&Point { row: next_r, col: this_box.col+1 }) {
                    frontier.clear();
                    for abox in boxes_in_the_way.drain() {
                        box_map.insert(abox);
                    }
                    break;
                }
                if box_map.remove(&Point { row: next_r, col: this_box.col }) {
                    frontier.push(Point{ row: next_r, col: this_box.col });
                    boxes_in_the_way.insert(Point {row: next_r, col: this_box.col});
                }
                if box_map.remove(&Point { row: next_r, col: this_box.col-1 }) {
                    frontier.push(Point{ row: next_r, col: this_box.col-1 });
                    boxes_in_the_way.insert(Point {row: next_r, col: this_box.col-1 });
                }
                if box_map.remove(&Point { row: next_r, col: this_box.col+1 }) {
                    frontier.push(Point{ row: next_r, col: this_box.col+1 });
                    boxes_in_the_way.insert(Point {row: next_r, col: this_box.col+1 });
                }
            }
            for mut abox in boxes_in_the_way.drain() {
                abox.row = if dir == '^' {abox.row - 1} else {abox.row + 1};
                box_map.insert(abox);
                botr = r;
            }
        } else {
            panic!("what is this dir {dir}");
        }
    }
    let mut result: u32 = 0;
    for abox in box_map {
        result += abox.row as u32 * 100 + abox.col as u32
    }
    result
}
fn main() {
    let day15 = read_to_string("input/day15.txt").expect("could not read file");

    let (map_text, seq_text) = day15.split_at(day15.find("\n\n").unwrap());

    
    let mut wall_map: HashSet<Point> = HashSet::new();
    let mut box_map: HashSet<Point> = HashSet::new();
    let mut botpos: Point = Point{row:0, col:0};

    for (l, line) in map_text.split("\n").enumerate() {
        for (c, char) in line.chars().enumerate() {
            if char == '#' {
                wall_map.insert(Point{row: l, col: c});
            } else if char == 'O' {
                box_map.insert(Point{row: l, col: c});
            } else if char == '@' {
                botpos = Point{row: l, col: c};
            } else if char == '.' {
                
            } else {
                panic!("what is this {char}");
            }
        }
    }

    println!("part1 answer is {}", solve_part1(botpos.clone(), &wall_map, box_map.clone(), seq_text));

    wall_map.clear();
    box_map.clear();

    for (l, line) in map_text.split("\n").enumerate() {
        for (c, char) in line.chars().enumerate() {
            if char == '#' {
                wall_map.insert(Point{row: l, col: c*2});
                wall_map.insert(Point{row: l, col: c*2+1});
            } else if char == 'O' {
                box_map.insert(Point{row: l, col: c*2});
            } else if char == '@' {
                botpos = Point{row: l, col: c*2};
            } else if char == '.' {

            } else {
                panic!("what is this {char}");
            }
        }
    }
    println!("part2 answer is {}", solve_part2(botpos, &wall_map, box_map, seq_text));
}