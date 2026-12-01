use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").expect("failed to read input");
    println!("Hello");

    fs::write("outputs/out.txt", "hello\n").unwrap();
}
