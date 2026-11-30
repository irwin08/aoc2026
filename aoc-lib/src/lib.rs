use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};

/// Path to `inputs/dayNN.txt` in the workspace root, whatever the current directory is.
pub fn input_path(day: u8) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../inputs")
        .join(format!("day{day:02}.txt"))
}

pub fn read_day_input(day: u8) -> Result<String> {
    let path = input_path(day);
    let input = read_to_string(&path)?;
    ensure!(
        !input.trim().is_empty(),
        "inputs/day{day:02}.txt is empty: paste your puzzle input into it"
    );
    Ok(input)
}

/// Reads a file, normalising CRLF to LF so splitting on "\n\n" works on Windows.
pub fn read_to_string<P: AsRef<Path>>(path: P) -> Result<String> {
    let p = path.as_ref();
    let text = fs::read_to_string(p)
        .with_context(|| format!("Failed to read input file: {}", p.display()))?;
    Ok(text.replace("\r\n", "\n"))
}

pub fn lines(input: &str) -> impl Iterator<Item = &str> {
    input.lines().map(str::trim_end)
}
