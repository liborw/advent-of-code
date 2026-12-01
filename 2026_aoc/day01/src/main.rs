use std::collections::{BTreeMap, HashMap};

use utils::{run_task, took};

fn main() {
    let input = include_str!("../input.txt");
    run_task!(|| part1(input));
    run_task!(|| part2(input));
}


fn parse(input: &str) -> Vec<usize> {
    input
        .lines()
        .map(|v| v.parse().unwrap())
        .collect()
}


fn part1(input: &str) -> usize {
    let mut counts = BTreeMap::new();
    parse(input)
        .into_iter()
        .for_each(|k| {counts.entry(k).and_modify(|c| *c+=1).or_insert(1); } );


    let mut count_b: Vec<(usize, usize)> = counts.into_iter().collect();

    count_b.sort_by_key(|(_, v)| *v);
    println!("{count_b:?}");
    count_b.into_iter().rev().take(3).map(|(k, _)| k).product()
}

fn part2(input: &str) -> usize {
    let mut counts = BTreeMap::new();
    parse(input)
        .into_iter()
        .for_each(|k| {counts.entry(k).and_modify(|c| *c+=1).or_insert(1); } );


    let mut count_b: Vec<(usize, usize)> = counts.into_iter().collect();

    count_b.sort_by_key(|(_, v)| *v);
    println!("{count_b:?}");
    count_b.into_iter().take(3).map(|(k, _)| k).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day01_part1_test() {
        let input = include_str!("../input_test.txt");
        assert_eq!(part1(input), 186276);
    }

    #[test]
    fn day01_part1_final_test() {
        let input = include_str!("../input.txt");
        assert_eq!(part1(input), 392977760);
    }

    #[test]
    fn day01_part2_test() {
        let input = include_str!("../input_test.txt");
        assert_eq!(part2(input), 193050);
    }

    #[test]
    fn day01_part2_final_test() {
        let input = include_str!("../input.txt");
        assert_eq!(part2(input), 93999312);
    }
}
