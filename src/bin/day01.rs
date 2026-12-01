use std::fs;
use std::collections::HashMap;

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").expect("failed to read input");
    let ids: Vec<i32> = input.lines().map(|x| x.parse().unwrap()).collect();
    // println!("{:?}", IDs);
    
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for &id in &ids {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut items: Vec<(&i32, &usize)> = counts.iter().collect();
    items.sort_by(|a, b| b.1.cmp(a.1));

    // println!("{:?}", items);

    // product of top 3 item id values
    let ans = items[0].0*items[1].0*items[2].0;
    println!("part 1: {ans}");

    // product of bottom 3 item id values
    let ans2 = items[items.len() - 1].0*items[items.len() - 2].0*items[items.len()-3].0;
    println!("part 2: {ans2}");

}
