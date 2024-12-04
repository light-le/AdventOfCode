use std::fs::read_to_string;

fn check_surroundings(mat: &Vec<&str>, l: usize, c: usize) -> u16 {
    let mut xmas_count: u16 = 0;
    
    if c <= mat[l].len() - 4 {
        let fwd = &mat[l][c..c+4];
        xmas_count += if fwd == "XMAS" || fwd == "SAMX" {1} else {0};

        if l <= mat.len() - 4 {
            let mut fwd_down = String::new();
            for r in l..l+4 {
                fwd_down.push(mat[r].chars().nth((r-l)+c).expect("could not get char"));
            }
            xmas_count += if fwd_down == "XMAS" || fwd_down == "SAMX" {1} else {0};
        }
    }

    if l <= mat.len() - 4 {
        let mut down = String::new();
        for r in l..l+4 {
            down.push(mat[r].chars().nth(c).expect("could not find char"));
        }
        xmas_count += if down == "XMAS" || down == "SAMX" {1} else {0};
        
        if c >= 3 {
            let mut bwd_down = String::new();
            for r in l..l+4 {
                bwd_down.push(mat[r].chars().nth(c-(r-l)).expect("could not get char"));
                xmas_count += if bwd_down == "XMAS" || bwd_down == "SAMX" {1} else {0};
            }
        }
    }

    xmas_count
}

fn check_surroundings_mas(mat: &Vec<&str>, l: usize, c: usize) -> u16 {
    let mut x_max_count: u16 = 0;

    let mut fwd_down = String::new();
    fwd_down.push(mat[l-1].chars().nth(c-1).expect("could not get char"));
    fwd_down.push('A');
    fwd_down.push(mat[l+1].chars().nth(c+1).expect("could not get char"));

    let mut bwd_up = String::new();
    bwd_up.push(mat[l+1].chars().nth(c-1).expect("could not get char"));
    bwd_up.push('A');
    bwd_up.push(mat[l-1].chars().nth(c+1).expect("could not get char"));

    if (fwd_down == "MAS" || fwd_down == "SAM") && (bwd_up == "MAS" || bwd_up == "SAM"){
        x_max_count = 1;
    }
    x_max_count
}

fn main() {
    let day4 = read_to_string("input/day4.txt").expect("could not read file");
    let lines: Vec<&str> = day4.split("\n").collect();

    let mut p1_count: u16 = 0;
    let mut p2_count: u16 = 0;

    let rows = lines.len();
    let cols = lines[0].len();

    for (l, line) in (&lines).into_iter().enumerate() {
        for (c, char) in line.chars().enumerate() {
            if char == 'X' || char == 'S' {
                p1_count += check_surroundings(&lines, l, c);
            } else if char == 'A' && l > 0 && l < rows-1 && c > 0 && c < cols-1{
                p2_count += check_surroundings_mas(&lines, l, c);
            }
        }
    }
    println!("part1 answer is {p1_count}");
    println!("part2 answer is {p2_count}");

}