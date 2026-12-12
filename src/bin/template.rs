fn main() {
    let input = std::fs::read_to_string("inputs/day03.txt").expect("missing input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> u64 {
    0
}

fn part2(input: &str) -> u64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part() {
        assert_eq!(part1(""), 0);
    }
}
