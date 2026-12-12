fn main() {
    let input = std::fs::read_to_string("inputs/day03.txt").expect("missing input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> u64 {
    let grid: Vec<Vec<u8>> = input
        .lines()
        .map(|line| line.trim().bytes().map(|b| u8::from(b == b'#')).collect())
        .collect();

    let mut total: u64 = 0;

    for (y, line) in grid.iter().enumerate() {
        let positions: Vec<usize> = line
            .iter()
            .enumerate()
            .filter(|&(_, &c)| c == 1)
            .map(|(i, _)| i)
            .collect();

        for (i, &left) in positions.iter().enumerate() {
            for &right in &positions[i + 1..] {
                let width = right - left;

                // .get() returns None if the row is outside the grid
                if let Some(bottom) = grid.get(y + width) {
                    if bottom[left] == 1 && bottom[right] == 1 {
                        total += 1;
                    }
                }
            }
        }
    }

    total
}

fn part2(input: &str) -> u64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(rows: &[&str], expected: u64) {
        let input = rows.join("\n");
        assert_eq!(part1(&input), expected, "failed for map:\n{input}");
    }

    #[test]
    fn one_square() {
        check(&[
            "#...#",
            ".....",
            ".....",
            ".....",
            "#...#",
        ], 1);
        check(&[
            ".#..#",
            ".....",
            ".....",
            ".#..#",
            ".....",
        ], 1);
        check(&[
            ".....",
            ".....",
            ".##..",
            ".##..",
            ".....",
        ], 1);
        check(&[
            "#.###",
            ".##.#",
            "##.##",
            ".#.#.",
            ".##.#",
        ], 1);
    }

    #[test]
    fn two_squares() {
        check(&[
            "#..#",
            ".##.",
            ".##.",
            "#..#",
        ], 2);
        check(&[
            "#...#",
            ".....",
            "..#.#",
            ".....",
            "#.#.#",
        ], 2);
        check(&[
            "#...#..",
            ".......",
            "..#...#",
            ".......",
            "#...#..",
            ".......",
            "..#...#",
        ], 2);
        check(&[
            ".##..",
            ".##.#",
            ".....",
            "#.##.",
            "..##.",
        ], 2);
    }

    #[test]
    fn five_squares() {
        check(&[
            "#.#.#",
            ".....",
            "#.#.#",
            ".....",
            "#.#.#",
        ], 5);
    }

    #[test]
    fn thirty_squares() {
        check(&[
            "#####",
            "#####",
            "#####",
            "#####",
            "#####",
        ], 30);
    }
}
