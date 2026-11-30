//! `cargo new-day <N>`: create the dayNN crate and an empty inputs/dayNN.txt.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};

const MAIN_TEMPLATE: &str = include_str!("../../templates/main.rs.txt");
const CARGO_TEMPLATE: &str = include_str!("../../templates/Cargo.toml.txt");

fn main() -> Result<()> {
    let arg = std::env::args()
        .nth(1)
        .context("Usage: cargo new-day <day number>")?;
    let day: u8 = arg
        .parse()
        .with_context(|| format!("'{arg}' is not a day number"))?;
    ensure!((1..=25).contains(&day), "Day must be between 1 and 25");

    let name = format!("day{day:02}");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let dir = root.join(&name);
    ensure!(!dir.exists(), "{name} already exists; leaving it alone");

    let fill = |template: &str| {
        template
            .replace("{{name}}", &name)
            .replace("{{day}}", &day.to_string())
    };
    fs::create_dir_all(dir.join("src"))?;
    fs::write(dir.join("Cargo.toml"), fill(CARGO_TEMPLATE))?;
    fs::write(dir.join("src/main.rs"), fill(MAIN_TEMPLATE))?;

    let input = aoc_lib::input_path(day);
    fs::create_dir_all(root.join("inputs"))?;
    if !input.exists() {
        fs::write(&input, "")?;
    }

    println!("Created {name}/src/main.rs and inputs/{name}.txt");
    println!("Puzzle: https://adventofcode.com/2026/day/{day}");
    println!("Input:  https://adventofcode.com/2026/day/{day}/input");
    Ok(())
}
