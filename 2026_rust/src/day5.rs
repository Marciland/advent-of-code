use itertools::Itertools as _;
use std::collections::HashSet;

fn press_button(current: u32, operation: &str, display_size: usize) -> Option<u32> {
    if operation.contains('*') {
        let mutliplier = operation
            .chars()
            .filter(|c| *c != '*')
            .join("")
            .parse::<u32>()
            .expect("mutliplier should be a number");

        let result = current * mutliplier;
        if result.to_string().len() > display_size {
            return None;
        }

        return Some(result);
    }
    if operation.contains('/') {
        let divisor = operation
            .chars()
            .filter(|c| *c != '/')
            .join("")
            .parse::<u32>()
            .expect("divisor should be a number");

        return Some(current / divisor);
    }
    if operation.contains("->") {
        let (old, new) = operation
            .split("->")
            .collect_tuple()
            .expect("should collect exactly two");

        return Some(
            current
                .to_string()
                .replace(old, new)
                .parse::<u32>()
                .expect("replace should still be u32"),
        );
    }
    if operation.contains("oct") {
        let result = format!("{current:o}")
            .parse::<u32>()
            .expect("current as ocatl is u32");

        if result.to_string().len() > display_size {
            return None;
        }

        return Some(result);
    }
    if operation.contains("bksp") {
        let mut current_string = current.to_string();
        return if current_string.len() == 1 {
            Some(0)
        } else {
            current_string.remove(current_string.len() - 1);
            Some(
                current_string
                    .parse::<u32>()
                    .expect("removed should still be u32"),
            )
        };
    }

    (current.to_string() + operation)
        .parse::<u32>()
        .map_or(None, |n| {
            if n.to_string().len() > display_size {
                None
            } else {
                Some(n)
            }
        })
}

fn get_reachable_numbers_sum(input: &str, presses: usize, display_size: usize) -> u32 {
    let mut reachable_numbers = HashSet::new();

    'outer: for button_combination in (1..=presses).flat_map(|presses| {
        std::iter::repeat_n(input.split(' ').map(|b| b.replace(['[', ']'], "")), presses)
            .multi_cartesian_product()
            .map(|combination| combination.into_iter().collect::<Vec<String>>())
    }) {
        let mut screen = 0;
        for button in button_combination {
            let Some(new_screen) = press_button(screen, &button, display_size) else {
                continue 'outer;
            };
            screen = new_screen;
        }

        if screen.to_string().len() > display_size {
            continue;
        }

        if reachable_numbers.contains(&screen) {
            continue;
        }

        reachable_numbers.insert(screen);
    }

    reachable_numbers.iter().sum()
}

#[allow(clippy::missing_panics_doc)]
pub fn solve() {
    let input = &std::fs::read_to_string(crate::input_file_path()).expect("Failed to read input");

    println!(
        "Part 1: {}",
        get_reachable_numbers_sum(input, 3, u32::MAX as usize)
    );

    println!("Part 2: {}", get_reachable_numbers_sum(input, 15, 4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        assert_eq!(get_reachable_numbers_sum(input, 3, u32::MAX as usize), 4268);
    }

    #[test]
    fn test_2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        assert_eq!(get_reachable_numbers_sum(input, 15, 4), 35_332_647);
    }
}
