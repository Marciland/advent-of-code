use std::{collections::HashMap, fs};

#[allow(clippy::missing_panics_doc)]
pub fn solve() {
    let input = fs::read_to_string(crate::input_file_path())
        .expect("Failed to read input")
        .split('\n')
        .filter_map(|line| {
            if line.trim().is_empty() {
                None
            } else {
                Some(line.trim().parse::<u32>().expect("Failed to parse number"))
            }
        })
        .collect::<Vec<u32>>();

    let mut container = HashMap::new();
    for &id in &input {
        *container.entry(id).or_insert(0) += 1;
    }

    let mut id_counts = container.iter().collect::<Vec<(&u32, &u32)>>();
    id_counts.sort_by(|a, b| b.1.cmp(a.1));

    let three_most_common = id_counts[0..3].iter().fold(1, |acc, (id, _)| acc * *id);
    println!("Part 1: {three_most_common}");

    let three_least_common = id_counts[id_counts.len() - 3..]
        .iter()
        .fold(1, |acc, (id, _)| acc * *id);
    println!("Part 2: {three_least_common}");
}
