use anyhow::Result;
use aoc_lib::read_day_input;

fn main() -> Result<()> {
    let input = read_day_input(2)?;
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    Ok(())
}

fn phi(c: char) -> i32 {
    match c {
	'r' => 0,
	'o' => 1,
	'y' => 2,
	'g' => 3,
	'b' => 4,
	'v' => 5,
	_ => panic!("Unknown char passed to phi! - {c}")
    }
}

fn inverse_phi(i: i32) -> char {
    match i {
	0 => 'r',
	1 => 'o',
	2 => 'y',
	3 => 'g',
	4 => 'b',
	5 => 'v',
	_ => panic!("int passed to inverse_phi outside of Z/6Z!")
    }
}

fn delta(state: char, instruction: char) -> i32 {
    let r = (phi(instruction) - phi(state)).rem_euclid(6);
    if  r != 0 {
	r
    } else {
	6
    }
}


fn part1(input: &str) -> String {
    // TODO: implement solution

    let program : Vec<char> = input.trim_end().chars().collect();
    let mut length : i32 = 0;

    for instruction in program {
	let del = delta(inverse_phi(length.rem_euclid(6)), instruction);
	length += del;
    }
    
    length.to_string()
}

fn part2(input: &str) -> String {
    // TODO: implement solution
    let _ = input;
    "".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "obbvb";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "16");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "TODO");
    }
}
