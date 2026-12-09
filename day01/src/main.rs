use anyhow::Result;
use aoc_lib::read_day_input;
use std::cmp::Reverse;
use std::collections::HashMap;

fn main() -> Result<()> {
    let input = read_day_input(1)?;
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    Ok(())
}

fn part1(input: &str) -> String {
    let mut map = HashMap::new();
    for line in input.lines() {
	*map.entry(line).or_insert(0) += 1;
    }

    let mut vec : Vec<(&str, i32)> = map.into_iter().collect();
    vec.sort_by_key(|&(_, count)| Reverse(count));

    let top_3 = &vec[..vec.len().min(3)];

    let a : i32 = top_3[0].0.parse().unwrap();
    let b : i32 = top_3[1].0.parse().unwrap();
    let c : i32 = top_3[2].0.parse().unwrap();
    
    (a * b * c).to_string()
}

fn part2(input: &str) -> String {
    let mut map = HashMap::new();
    for line in input.lines() {
	*map.entry(line).or_insert(0) += 1;
    }

    let mut vec : Vec<(&str, i32)> = map.into_iter().collect();
    vec.sort_by_key(|&(_, count)| Reverse(count));

    let bottom_3 = &vec[vec.len().saturating_sub(3)..];

    let a : i32 = bottom_3[0].0.parse().unwrap();
    let b : i32 = bottom_3[1].0.parse().unwrap();
    let c : i32 = bottom_3[2].0.parse().unwrap();
    
    (a * b * c).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "186276");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "193050");
    }
}
