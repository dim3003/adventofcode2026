use std::collections::HashMap;

fn main() {
    let input = std::fs::read_to_string("inputs/day01.txt").expect("missing input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> u64 {
    let mut result: u64 = 1;
    let numbers: Vec<u64> = input
        .lines()
        .map(|l| l.trim().parse().unwrap())
        .collect();

    let mut counts: HashMap<u64, u32> = HashMap::new();
    for n in &numbers{
        *counts.entry(*n).or_insert(0) += 1;
    }

    let mut pairs: Vec<(&u64, &u32)> = counts.iter().collect();
    pairs.sort_by_key(|&(_, v)| std::cmp::Reverse(*v));
    
    for (num, _count) in pairs.iter().take(3) {
        result *= **num;
    }
    result
}

fn part2(input: &str) -> u64 {
    let mut result: u64 = 1;
    let numbers: Vec<u64> = input
        .lines()
        .map(|l| l.trim().parse().unwrap())
        .collect();

    let mut counts: HashMap<u64, u32> = HashMap::new();
    for n in &numbers{
        *counts.entry(*n).or_insert(0) += 1;
    }

    let mut pairs: Vec<(&u64, &u32)> = counts.iter().collect();
    pairs.sort_by_key(|&(_, v)| *v);
    
    for (num, _count) in pairs.iter().take(3) {
        result *= **num;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
