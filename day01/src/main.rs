use anyhow::Result;
use aoc_lib::read_day_input;

fn main() -> Result<()> {
    let input = read_day_input(1)?;
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    Ok(())
}

fn part1(input: &str) -> String {
    // TODO: implement solution
    let _ = input;
    "".to_string()
}

fn part2(input: &str) -> String {
    // TODO: implement solution
    let _ = input;
    "".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "TODO");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "TODO");
    }
}
