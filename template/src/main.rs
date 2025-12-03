use std::fs;
use std::time::Instant;

fn part1(input: &str) -> usize {
    // TODO: Implement part 1
    0
}

fn part2(input: &str) -> usize {
    // TODO: Implement part 2
    0
}

fn main() {
    let day = env!("CARGO_PKG_NAME");
    let input_path = format!("inputs/{}.txt", day);
    let input = fs::read_to_string(&input_path)
        .unwrap_or_else(|_| panic!("Failed to read {}", input_path));
    
    let start = Instant::now();
    let result1 = part1(&input);
    let time1 = start.elapsed();
    println!("Part 1: {} ({:.2?})", result1, time1);
    
    let start = Instant::now();
    let result2 = part2(&input);
    let time2 = start.elapsed();
    println!("Part 2: {} ({:.2?})", result2, time2);
}

#[cfg(test)]
mod tests;