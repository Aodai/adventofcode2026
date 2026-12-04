use std::fs;

fn solve_part1(waypoints: &str) -> i32 {
    let colors = "roygbv"; // Example from the problem statement
    let mut position = 0;
    let mut total_distance = 0;

    for instruction in waypoints.trim().chars() {
        let target = colors.find(instruction).unwrap() as i32;

        let mut distance = (target - position).rem_euclid(6);
        if distance == 0 {
            distance = 6;
        }

        position = target;
        total_distance += distance;
    }
    return total_distance;
}

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    println!("Part 1: {}", solve_part1(&input));
}
