use std::fs;
use std::collections::HashMap;

fn main(){
    let input = fs::read_to_string("inputs/day02.txt").expect("failed to read");
    let initial_coords = input.chars();
    let mut frequencies: HashMap<char, usize> = HashMap::new();

    for coord in initial_coords {
        *frequencies.entry(coord).or_insert(0) += 1;
    }    

    let mut pos_LUT = [0;256];
    let path = "roygbv";
    for (step, c) in path.chars().enumerate() {
        let i = c as usize;
        pos_LUT[i] = step;
    }

    let mut coords: Vec<char> = Vec::new();
    // first furthest is always r, since we start at an r
    coords.extend(vec!['r';frequencies.get(&'r').copied().unwrap_or(0)]);
    // add the rest.moving from the end of the list backwards always gives the furthest. 
    for (i, c) in path.char_indices().rev() {
        if i == 0 {break;}

        coords.extend(vec![c;frequencies.get(&c).copied().unwrap_or(0)]);
    }



    // calculate distance
    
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