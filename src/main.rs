
mod module;
mod modules;
mod network;
use std::fs;
use network::{Network, NetworkError};

fn part1(input: &str) -> Result<usize, NetworkError> {
    let mut network = Network::parse(input)?;

    let mut total_low = 0;
    let mut total_high = 0;

    for _ in 0..1000 {
        let (low, high) = network.press_button();

        total_low += low;
        total_high += high;
    }

    Ok(total_low * total_high)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let input = fs::read_to_string("data.txt")?;
    let result = part1(&input)?;

    println!("Part 1: {result}");

    Ok(())
}
