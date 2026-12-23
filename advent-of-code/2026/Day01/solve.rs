use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;
use std::time::Instant;

fn set_working_dir() {
    let path = Path::new(file!());
    env::set_current_dir(path.parent().unwrap()).unwrap();
}

type Item = i64;

// Custom input parser - modify based on problem
fn read_input(path: &str) -> Vec<Item> {
    fs::read_to_string(path)
        .expect(&format!("Failed to read {}", path))
        .lines()
        .map(|s| s.parse().unwrap())
        .collect()
}

// Helper functions here

fn frequencies(input: &[Item]) -> Vec<(Item, usize)> {
    let mut m = HashMap::new();
    for &v in input {
        *m.entry(v).or_default() += 1;
    }
    m.into_iter().collect()
}

fn part1(input: &[Item]) -> i64 {
    let mut freq = frequencies(input);
    freq.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    freq.truncate(3);
    freq.iter().map(|x| x.0).product()
}

fn part2(input: &[Item]) -> i64 {
    let mut freq = frequencies(input);
    freq.sort_unstable_by(|a, b| a.1.cmp(&b.1));
    freq.truncate(3);
    freq.iter().map(|x| x.0).product()
}

fn main() {
    set_working_dir();

    let example = read_input("example.txt");
    let input = read_input("input.txt");
    let part1_example_ans = 186276;
    let part2_example_ans = 193050;

    assert_eq!(part1(&example), part1_example_ans, "Part1 example failed");
    assert_eq!(part2(&example), part2_example_ans, "Part2 example failed");

    let t1 = Instant::now();
    let p1 = part1(&input);
    let elapsed1 = t1.elapsed().as_secs_f64() * 1000.0;

    let t2 = Instant::now();
    let p2 = part2(&input);
    let elapsed2 = t2.elapsed().as_secs_f64() * 1000.0;

    println!("Part1: {} ({:.3}ms)", p1, elapsed1);
    println!("Part2: {} ({:.3}ms)", p2, elapsed2);
}
