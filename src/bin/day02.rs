fn main() {
    let input = std::fs::read_to_string("inputs/day02.txt").expect("missing input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> u64 {
    let roygbv = "roygbv";
    let mut prev = 0;
    let mut result: u64 = 0;

    for letter in input.trim().chars() {
        let idx = roygbv.find(letter).unwrap();
        result += ((idx + 5 - prev) % 6 + 1) as u64;
        prev = idx;
    }
    result
}

fn part2(input: &str) -> u64 {
    let roygbv = "roygbv";
    let mut counts = [0usize; 6];

    for c in input.trim().chars() {
        counts[roygbv.find(c).unwrap()] += 1;
    }

    let mut total = input.trim().chars().count();
    let mut cur = 0; 
    let mut result: u64 = 0;

    while total > 0 {
        for d in (1..=6).rev() {
            let i = (cur + d) % 6; 
            if counts[i] > 0 {
                counts[i] -= 1;
                total -= 1;
                result += d as u64;
                cur = i;
                break;
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_first_letter_v() {
        assert_eq!(part1("v"), 5);
    }

    #[test]
    fn test_part1_vr() {
        assert_eq!(part1("vr"), 6);
    }

    #[test]
    fn test_part1_or() {
        assert_eq!(part1("or"), 6);
    }

}
