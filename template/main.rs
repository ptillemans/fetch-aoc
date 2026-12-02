use aoc_{{year}}_{{day}}::{AocError, INPUT, InputModel, part1, part2};

fn main() -> Result<(), AocError> {
    let input: InputModel = INPUT.parse()?;
    let part1_result = part1(&input)?;
    println!("Part1: {}", part1_result);
    println!("--------------");
    let part2_result = part2(&input)?;
    println!("Part2: {}", part2_result);
    Ok(())
}
