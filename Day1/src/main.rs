use std::fs;
use std::io;
use std::collections::HashMap;

fn main() -> io::Result<()> {
    let content = fs::read_to_string("input.txt")?;

    let numbers: Vec<i32> = content
        .split_whitespace()
        .map(|s| s.parse().expect("Not a valid number"))
        .collect();



    let mut ans_part1 = 1;
    let list: Vec<i32> = most_frequent_numbers(&numbers, 3);

    for item in &list {
        ans_part1 *= item;
    }
    let mut ans_part2 = 1;
    for item in &least_frequent_numbers(&numbers, 3) {
        ans_part2 *= item;
    }

    println!("Part 1: {}", ans_part1);
    println!("Part 2: {}", ans_part2);
    Ok(())
}
fn most_frequent_numbers(numbers: &[i32], top_n: usize) -> Vec<i32> {
    let mut counts = HashMap::new();

    for &number in numbers {
        *counts.entry(number).or_insert(0) += 1;
    }

    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    sorted
        .into_iter()
        .take(top_n)
        .map(|(&number, _)| number)
        .collect()
}

fn least_frequent_numbers(numbers: &[i32], bottom_n: usize) -> Vec<i32> {
    let mut counts = HashMap::new();

    for &number in numbers {
        *counts.entry(number).or_insert(0) += 1;
    }

    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(b.1));

    sorted
        .into_iter()
        .take(bottom_n)
        .map(|(&number, _)| number)
        .collect()
}