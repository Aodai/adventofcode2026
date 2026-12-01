use std::{fs::{File}, io::{BufRead, BufReader}};
use std::collections::HashMap;

fn read_input(input: &str) -> Vec<i32> {
    let file = File::open(input).expect("Could not open file");
    let reader  = BufReader::new(file);
    let mut ids: Vec<i32> = Vec::new();

    for line in reader.lines() {
        let line = line.expect("Could not read line");
        let id: i32 = line.trim().parse().expect("Could not parse line as integer");
        ids.push(id);
    }

    return  ids;
}

fn solve_part1(ids: &Vec<i32>) -> i32 {
    let mut frequency = HashMap::new();
    for &id in ids {
        *frequency.entry(id).or_insert(0) += 1;
    }
    
    let mut sorted: Vec<_> = frequency.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));
    return sorted[0].0 * sorted[1].0 * sorted[2].0;
}

fn solve_part2(ids: &Vec<i32>) -> i32 {
    let mut frequency = HashMap::new();
    for &id in ids {
        *frequency.entry(id).or_insert(0) += 1;
    }
    
    let mut sorted: Vec<_> = frequency.into_iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(&b.1));
    return sorted[0].0 * sorted[1].0 * sorted[2].0;
}

fn main() {
    let input_file = "input.txt";
    let ids = read_input(input_file);
    let result1 = solve_part1(&ids);
    let result2 = solve_part2(&ids);
    println!("Result (Part 1): {}", result1);
    println!("Result (Part 2): {}", result2);
}