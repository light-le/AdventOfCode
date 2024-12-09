use std::{collections::{HashMap, HashSet}, fs::read_to_string, usize};


#[derive(Debug)]
struct Guard <'a> {
    origin: (usize, usize),
    r: usize,
    c: usize,
    dir: char,
    obs_map: &'a HashSet<(usize, usize)>,
    max_cols: usize,
    max_rows: usize,
    hist_steps: HashMap<(usize, usize), char>,
}

impl Guard <'_> {
    fn walk(&mut self) -> &str {
        if self.hist_steps.get(&(self.r, self.c)).copied().unwrap_or('.') == self.dir {
            return "looped"
        }
        self.hist_steps.insert((self.r, self.c), self.dir);

        if self.dir == '<' {
            return self.walk_left();
        } else if self.dir == '>' {
            return self.walk_right();
        } else if self.dir == '^' {
            return self.walk_up();
        } else if self.dir == 'v' {
            return self.walk_down();
        } else {
            return "what is this dir?";
        }
    }

    fn walk2(&mut self) -> (&str, (usize, usize)) {
        if self.dir == '<' {
            return self.walk_left2();
        } else if self.dir == '>' {
            return self.walk_right2();
        } else if self.dir == '^' {
            return self.walk_up2();
        } else if self.dir == 'v' {
            return self.walk_down2();
        } else {
            return ("what is this dir?", self.origin);
        }
    }

    fn walk_left(&mut self) -> &str {
        self.dir = '<';
        if self.c == 0 {
            return "Finished";
        }
        if self.obs_map.contains(&(self.r, self.c-1)) {
            return self.walk_up();
        }
        self.c -= 1;
        "Walked left"
    }

    fn walk_left2(&mut self) -> (&str, (usize, usize)) {
        self.dir = '<';
        
        if self.c == 0 {
            return ("Finished", self.origin);
        }
        
        if self.obs_map.contains(&(self.r, self.c-1)) {
            return self.walk_up2();
        }
        
        let mut new_obs: (usize, usize) = (self.r, self.c-1);
        if !self.release_tiny_guard('^', new_obs){
            new_obs = self.origin;
        }
        self.c -= 1;
        self.hist_steps.insert((self.r, self.c), self.dir);
        ("Walked left", new_obs)
    }

    fn release_tiny_guard(&self, dir: char, tiny_obs: (usize, usize)) -> bool {
        let mut new_obs = false;

        let mut tiny_map = self.obs_map.clone();
        tiny_map.insert(tiny_obs);
        
        let mut tiny_guard = Guard {
            dir,
            hist_steps: HashMap::new(), //from([((self.r, self.c), dir)]),
            obs_map: &tiny_map,
            ..*self
        };

        // println!("tiny starting {} {} {} {}", tiny_guard.r, tiny_guard.c, tiny_guard.dir, tiny_guard.hist_steps.len());
        
        loop {
            let tiny_status = tiny_guard.walk();
            if tiny_status == "Finished" {
                break;
            } else if tiny_status == "looped" {
                new_obs = true;
                break;
            }
            // if self.hist_steps.get(&(tiny_guard.r, tiny_guard.c)).copied().unwrap_or('.') == tiny_guard.dir {
                //     new_obs = true;
                //     break;
                // }
            }
            
        // println!("tiny finishing {} {} {} {:?}", tiny_guard.r, tiny_guard.c, tiny_guard.dir, tiny_guard.hist_steps);
        // if tiny_obs == (2, 7) {
            // println!("tiny walking {} {} {} {}", tiny_guard.r, tiny_guard.c, tiny_guard.dir, tiny_guard.hist_steps.len());
        // }
            
        new_obs
    }
    
    fn look_up(&self) -> bool {
        if self.r == 0 {
            return false;
        }
        let mut look_row = self.r - 1;
        let mut new_obs: bool = false;
        
        while !self.obs_map.contains(&(look_row, self.c)) {
            if self.hist_steps.get(&(look_row, self.c)).copied().unwrap_or('.') == '^' {
                new_obs = true;
                break;
            }
            if look_row == 0 {
                break;
            }
            look_row -= 1;
        } 
        new_obs
    }
    
    fn walk_up(&mut self) -> &str {
        self.dir = '^';
        if self.r == 0 {
            return "Finished";
        }
        if self.obs_map.contains(&(self.r-1, self.c)) {
            return self.walk_right();
        }
        self.r -= 1;
        "Walked up"
    }
    
    fn walk_up2(&mut self) -> (&str, (usize, usize)) {
        self.dir = '^';
        if self.r == 0 {
            return ("Finished", self.origin);
        }
        if self.obs_map.contains(&(self.r-1, self.c)) {
            return self.walk_right2();
        }

        let mut new_obs: (usize, usize) = (self.r-1, self.c);
        if !self.release_tiny_guard('>', new_obs) {
            new_obs = self.origin;
        }
        
        self.r -= 1;
        self.hist_steps.insert((self.r, self.c), self.dir);
        ("Walked up", new_obs)
    }
    
    fn look_right(&self) -> bool {
        let mut look_col = self.c + 1;
        let mut new_obs: bool = false;
        
        while look_col < self.max_cols && !self.obs_map.contains(&(self.r, look_col)) {
            if self.hist_steps.get(&(self.r, look_col)).copied().unwrap_or('.') == '>' {
                new_obs = true;
                break;
            }
            look_col += 1;
        } 
        new_obs
    }
    
    fn walk_right(&mut self) -> &str {
        self.dir = '>';
        if self.c+1 == self.max_cols {
            return "Finished";
        }
        if self.obs_map.contains(&(self.r, self.c+1)) {
            return self.walk_down();
        }
        self.c += 1;
        "Walked right"
    }
    
    fn walk_right2(&mut self) -> (&str, (usize, usize)) {
        self.dir = '>';
        if self.c+1 == self.max_cols {
            return ("Finished", self.origin);
        }
        if self.obs_map.contains(&(self.r, self.c+1)) {
            return self.walk_down2();
        }
        let mut new_obs: (usize, usize) = (self.r, self.c+1);
        if !self.release_tiny_guard('v', new_obs) {
            new_obs = self.origin
        }
        self.c += 1;
        self.hist_steps.insert((self.r, self.c), self.dir);
        ("Walked right", new_obs)
    }
    
    fn look_down(&self) -> bool {
        let mut look_row = self.r + 1;
        let mut new_obs: bool = false;
        
        while look_row < self.max_rows && !self.obs_map.contains(&(look_row, self.c)) {
            if self.hist_steps.get(&(look_row, self.c)).copied().unwrap_or('.') == 'v' {
                new_obs = true;
                break;
            }
            look_row += 1;
        } 
        new_obs
    }
    
    fn walk_down(&mut self) -> &str {
        self.dir = 'v';
        if self.r+1 == self.max_rows {
            return "Finished";
        }
        if self.obs_map.contains(&(self.r+1, self.c)) {
            return self.walk_left();
        }
        self.r += 1;
        "Walked down"
    }
    
    fn walk_down2(&mut self) -> (&str, (usize, usize)) {
        self.dir = 'v';
        if self.r+1 == self.max_rows {
            return ("Finished", self.origin);
        }
        if self.obs_map.contains(&(self.r+1, self.c)) {
            return self.walk_left2();
        }
        let mut new_obs: (usize, usize) = (self.r+1, self.c);
        if !self.release_tiny_guard('<', new_obs) {
            new_obs = self.origin
        }
        self.r += 1;
        self.hist_steps.insert((self.r, self.c), self.dir);
        ("Walked down", new_obs)
    }

    fn look_left(&self) -> bool {
        if self.c == 0 {
            return false;
        }
        let mut look_col = self.c - 1;
        let mut new_obs: bool = false;
        
        while !self.obs_map.contains(&(self.r, look_col)) {
            if self.hist_steps.get(&(self.r, look_col)).copied().unwrap_or('.') == '<' {
                new_obs = true;
                break;
            }
            if look_col == 0 {
                break;
            }
            look_col -= 1;
        } 
        new_obs
    }
}

fn main() {
    let day6 = read_to_string("input/day6.txt").expect("Could not read file");
    let lines = day6.split("\n");

    let mut obs_map: HashSet<(usize, usize)> = HashSet::new();

    let mut guard_info: (usize, usize, char) = (0, 0, '.');

    let mut cols: usize = 0;
    let rows: usize = lines.clone().count();

    for (l, line) in lines.enumerate() {
        cols = line.chars().count();
        for (c, char) in line.chars().enumerate() {
            if char == '#' {
                obs_map.insert((l, c));

            } else if ['>', '<', '^', 'v'].contains(&char) {
                guard_info = (l, c, char);
            }
        }
    }
    
    let mut guard = Guard{
        origin: (guard_info.0, guard_info.1),
        r: guard_info.0, c: guard_info.1, dir: guard_info.2,
        obs_map: &obs_map, max_cols: cols, max_rows: rows,
        hist_steps: HashMap::from([((guard_info.0, guard_info.1), guard_info.2)]),
    };

    // let mut new_obs_count = 0;
    let mut new_obs_set: HashSet<(usize, usize)> = HashSet::new();
    loop {
        let (status, new_obs) = guard.walk2();
        new_obs_set.insert(new_obs);
        if status == "Finished" {
            break;
        }
        if new_obs != (guard_info.0, guard_info.1) {
            println!("{} {} {} {} {:?}", guard.r, guard.c, guard.dir, guard.hist_steps.len(), new_obs);
        }
    }
    new_obs_set.remove(&guard.origin);

    println!("part1 answer is {}", guard.hist_steps.len());
    println!("part2 answer is {} {:?}", new_obs_set.len(), new_obs_set);

}