use std::fs;

fn main(){
    let input = fs::read_to_string("inputs/day02.txt").expect("failed to read");
    let coords = input.chars();

    let mut pos_LUT = [0;256];
    let path = "roygbv";
    for (step, c) in path.chars().enumerate() {
        let i = c as usize;
        pos_LUT[i] = step;
    }
    
    let mut length = 0;
    let mut prev_pos = 0;
    for c in coords {
        length += ((pos_LUT[c as usize] as i32 - prev_pos) + 6) % 6;
        if pos_LUT[c as usize] as i32 == prev_pos {
            length += 6;
        }
        prev_pos = pos_LUT[c as usize] as i32;
    }

    println!("route length: {length}");
}