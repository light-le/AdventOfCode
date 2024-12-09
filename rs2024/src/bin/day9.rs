use std::fs::read_to_string;

fn calculate_check_sum(final_process: Vec<u32>) -> u64 {
    let mut check_sum: u64 = 0;
    for (c, number) in final_process.iter().enumerate() {
        check_sum += (c as u64) * (*number as u64);
    }
    check_sum
}


fn part1_rearrange(disk_map: String) -> Vec<u32> {
    let mut final_process = Vec::new();

    let mut start_file_id: u32 = 0;
    let mut end_file_id: u32 = (disk_map.len() as u32)/2 + 1;
    let mut disk_chars = disk_map.chars();

    let mut rev_disk_chars = disk_map.chars().rev();

    let mut end_file_count: u32 = 0;
    'forward: loop {
        let file_count = disk_chars.next().unwrap().to_digit(10).expect("could not convert to digit");

        for _ in 0..file_count {
            final_process.push(start_file_id);
        }
        
        let mut space_count = disk_chars.next().unwrap().to_digit(10).expect("could not convert to digit");
        
        loop {
            if space_count == 0 {
                break;
            }

            if end_file_count == 0 {
                end_file_id -= 1;
                if end_file_id == start_file_id {
                    break 'forward;
                }
                end_file_count = rev_disk_chars.next().unwrap().to_digit(10).expect("could not convert end file char to digit");
                rev_disk_chars.next();
            }

            final_process.push(end_file_id);

            end_file_count -= 1;
            space_count -= 1;
        }
        start_file_id += 1;
        if start_file_id == end_file_id {
            for _ in 0..end_file_count {
                final_process.push(start_file_id);
            }
            break;
        }
    }
    final_process
}

fn part2_rearrange(disk_map: String) -> Vec<u32> {
    let mut final_process = Vec::new();

    let end_file_id = disk_map.len()/2;
    
    let mut file_counts: Vec<(usize, usize, u8)> = Vec::new();
    let mut space_counts: Vec<(usize, u8)> = Vec::new();


    let mut disk_chars = disk_map.chars();
    let mut start_file_id: usize = 0;
    let mut index: usize = 0;
    loop {
        let file_count = disk_chars.next().unwrap().to_digit(10).expect("could not convert to digit");
        file_counts.push((index, start_file_id, file_count as u8));

        final_process.append(&mut vec![start_file_id as u32; file_count as usize]);
        index += file_count as usize;
        
        start_file_id += 1;
        if start_file_id > end_file_id {
            break;
        }

        let space_count = disk_chars.next().unwrap().to_digit(10).expect("could not convert to digit");
        space_counts.push((index, space_count as u8));

        final_process.append(&mut vec![0; space_count as usize]);
        index += space_count as usize;
    }

    'file: loop {
        let (file_index, file_id, file_count) = file_counts.pop().expect("no more element");

        let mut si: usize = 0;
        'space: loop {
            let (mut space_index, mut space_count) = space_counts[si];
            if space_index >= file_index {
                break 'space;
            }
            if file_count <= space_count {
                for i in 0..file_count as usize {
                    final_process[file_index+i] = 0;
                    final_process[space_index+i] = file_id as u32;
                }
                space_count -= file_count;
                space_index += file_count as usize;
                space_counts[si] = (space_index, space_count);
                break 'space;
            }
            si += 1;
        }
        if file_id == 0 {
            break 'file;
        }
    }
    final_process
}

fn main() {
    let day9 = read_to_string("input/day9.txt").expect("could not read file");

    let part1_answer = part1_rearrange(day9.clone());
    println!("part1 answer is {}", calculate_check_sum(part1_answer));

    let part2_answer = part2_rearrange(day9);
    println!("part2 answer is {}", calculate_check_sum(part2_answer));
}


#[cfg(test)]
mod tests {
    use crate::{calculate_check_sum, part1_rearrange, part2_rearrange};


    #[test]
    fn test_calculate_checksum() {
        let result = calculate_check_sum(vec![0, 2, 2, 1, 1, 1, 2, 2, 2]);
        assert_eq!(result, 60);
    }

    #[test]
    fn test_simple_rearrange() {
        let result = part1_rearrange(String::from("12345"));
        assert_eq!(result, vec![0, 2, 2, 1, 1, 1, 2, 2, 2]);
    }

    #[test]
    fn test_sample_problem() {
        let re_arrange = part1_rearrange(String::from("2333133121414131402"));
        let check_sum = calculate_check_sum(re_arrange);
        assert_eq!(check_sum, 1928);
    }

    #[test]
    fn test_check_sum_p2 () {
        let result = calculate_check_sum(vec![0,0,9,9,2,1,1,1,7,7,7,0,4,4,0,3,3,3,0,0,0,0,5,5,5,5,0,6,6,6,6,0,0,0,0,0,8,8,8,8,0,0]);
        assert_eq!(result, 2858);
    }

    #[test]
    fn re_arrange_part2() {
        let result = part2_rearrange(String::from("2333133121414131402"));
        assert_eq!(result, vec![0,0,9,9,2,1,1,1,7,7,7,0,4,4,0,3,3,3,0,0,0,0,5,5,5,5,0,6,6,6,6,0,0,0,0,0,8,8,8,8,0,0]);
    }
}