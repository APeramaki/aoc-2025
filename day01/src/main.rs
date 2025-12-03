use std::fs;
use std::time::Instant;

struct Safe {
    value: u16,
    limit: u16,
}

impl Safe {
    pub fn new(initial_value: u16, limit: u16) -> Self {
        
        Safe {
            value: (initial_value % limit),
            limit,
        }
    }

    pub fn add(&mut self, value: u16) -> Option<()> {
        self.value = (self.value + value) % self.limit;
        if self.value == 0 {
            Some(())
        } else {
            None
        }
    }
    pub fn sub(&mut self, value: u16) -> Option<()> {
        self.value = (((self.value as i16 - (value % self.limit) as i16) + self.limit as i16)
            % self.limit as i16) as u16;
        if self.value == 0 {
            Some(())
        } else {
            None
        }
    }
}

fn part1(input: &str) -> usize {
    let mut safe = Safe::new(50, 100);
    input.lines().filter_map(|line|{
        
        let direction = line.chars().next();
        let number_str= &line[1..].parse::<u16>();
    
        match (&direction, &number_str) {
            (Some('R'), Ok(num)) => safe.add(*num),
            (Some('L'), Ok(num)) => safe.sub(*num),
            _ => panic!("Invalid direction or number!"),
        }
    }).count()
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