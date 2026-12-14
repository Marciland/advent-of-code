use itertools::Itertools as _;
use std::collections::HashSet;

fn press_button(current: u32, operation: &str) -> u32 {
    if operation.contains('*') {
        let mutliplier = operation
            .chars()
            .filter(|c| *c != '*')
            .join("")
            .parse::<u32>()
            .expect("mutliplier should be a number");

        return current * mutliplier;
    }
    if operation.contains('/') {
        let divisor = operation
            .chars()
            .filter(|c| *c != '/')
            .join("")
            .parse::<u32>()
            .expect("divisor should be a number");

        return current / divisor;
    }
    if operation.contains("->") {
        let (old, new) = operation
            .split("->")
            .collect_tuple()
            .expect("should collect exactly two");
        return current
            .to_string()
            .replace(old, new)
            .parse::<u32>()
            .expect("replace should still be u32");
    }
    if operation.contains("oct") {
        return format!("{current:o}")
            .parse::<u32>()
            .expect("current as ocatl is u32");
    }
    if operation.contains("bksp") {
        let mut current_string = current.to_string();
        return if current_string.len() == 1 {
            0
        } else {
            current_string.remove(current_string.len() - 1);
            current_string
                .parse::<u32>()
                .expect("removed should still be u32")
        };
    }

    (current.to_string() + operation)
        .parse::<u32>()
        .expect("appending a number should stay a number")
}

fn generate_combinations(buttons: &[String], button_presses: usize) -> Vec<Vec<String>> {
    (1..=button_presses)
        .flat_map(|presses| {
            std::iter::repeat_n(buttons.iter(), presses)
                .multi_cartesian_product()
                .map(|combination| combination.into_iter().cloned().collect())
        })
        .collect()
}

fn get_reachable_numbers_sum(buttons: &[String], presses: usize, display_size: usize) -> u32 {
    let mut reachable_numbers = HashSet::new();

    for button_combination in generate_combinations(buttons, presses) {
        let mut screen = 0;
        for button in button_combination {
            screen = press_button(screen, &button);
        }
        reachable_numbers.insert(screen);
    }

    reachable_numbers
        .iter()
        .filter(|number| number.to_string().len() <= display_size)
        .sum()
}

#[allow(clippy::missing_panics_doc)]
pub fn solve() {
    let input = &std::fs::read_to_string(crate::input_file_path())
        .expect("Failed to read input")
        .split(' ')
        .map(|b| b.replace(['[', ']'], ""))
        .collect::<Vec<String>>();

    println!(
        "Part 1: {}",
        get_reachable_numbers_sum(input, 3, u32::MAX as usize)
    );

    println!("Part 2: {}", get_reachable_numbers_sum(input, 10, 4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        assert_eq!(
            get_reachable_numbers_sum(
                &input
                    .split(' ')
                    .map(|b| b.replace(['[', ']'], ""))
                    .collect::<Vec<String>>(),
                3,
                u32::MAX as usize
            ),
            4268
        );
    }

    #[test]
    fn test_2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        assert_eq!(
            get_reachable_numbers_sum(
                &input
                    .split(' ')
                    .map(|b| b.replace(['[', ']'], ""))
                    .collect::<Vec<String>>(),
                10,
                4
            ),
            35_332_647
        );
    }
}
