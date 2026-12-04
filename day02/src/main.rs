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

fn solve_part2(waypoints: &str) -> i32 {
    let colors = "roygbv";
    let mut counts = [0; 6];
    let mut total_instructions = 0;

    for instruction in waypoints.trim().chars() {
        let idx = colors.find(instruction).unwrap() as i32;
        counts[idx as usize] += 1;
        total_instructions += 1;
    }

    let mut position = 0;
    let mut total_distance = 0;

    for _ in 0..total_instructions {
        let mut best_target = 0;
        let mut best_distance = 0;

        for target in 0_i32..6 {
            if counts[target as usize] > 0 {
                let mut distance = (target - position).rem_euclid(6);
                if distance == 0 {
                    distance = 6;
                }

                if distance > best_distance {
                    best_distance = distance;
                    best_target = target;
                }
            }
        }

        counts[best_target as usize] -= 1;
        position = best_target;
        total_distance += best_distance;
    }

    total_distance
}

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    println!("Part 1: {}", solve_part1(&input));
    println!("Part 2: {}", solve_part2(&input));
}
