#[derive(Clone, Copy, Eq, PartialOrd, Ord)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Joker,
}

impl PartialEq for Color {
    fn eq(&self, other: &Self) -> bool {
        match self {
            Self::Red => matches!(other, Self::Red | Self::Joker),
            Self::Orange => matches!(other, Self::Orange | Self::Joker),
            Self::Yellow => matches!(other, Self::Yellow | Self::Joker),
            Self::Green => matches!(other, Self::Green | Self::Joker),
            Self::Blue => matches!(other, Self::Blue | Self::Joker),
            Self::Violet => matches!(other, Self::Violet | Self::Joker),
            Self::Joker => true,
        }
    }
}

impl TryFrom<char> for Color {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            '?' => Ok(Self::Joker),
            _ => Err("Unknown Color"),
        }
    }
}

struct Barcode(Vec<Color>);

impl From<&str> for Barcode {
    fn from(value: &str) -> Self {
        Self(
            value
                .trim()
                .chars()
                .map(|c| c.try_into().expect("Failed to parse color"))
                .collect::<Vec<Color>>(),
        )
    }
}

fn get_shortest_sequence(barcode: &[Color]) -> usize {
    if barcode.is_empty() {
        return 1;
    }

    for sequence_length in 1..=barcode.len() {
        let mut instructions = vec![Color::Joker; sequence_length];
        let mut possible = true;

        for (barcode_position, &barcode_color) in barcode.iter().enumerate() {
            let instruction = &mut instructions[barcode_position % sequence_length];
            if matches!(instruction, Color::Joker) {
                *instruction = barcode_color;
            } else if *instruction != barcode_color {
                possible = false;
                break;
            }
        }

        if possible {
            return sequence_length;
        }
    }

    unreachable!("A barcode always matches a sequence of its own length")
}

fn get_required_instructions(barcodes: &[Barcode]) -> usize {
    let mut required_instructions = 0;

    for barcode in barcodes {
        required_instructions += get_shortest_sequence(&barcode.0);
    }

    required_instructions
}

fn parse_input(input: &str) -> Vec<Barcode> {
    input
        .split('\n')
        .map(Barcode::from)
        .collect::<Vec<Barcode>>()
}

#[allow(clippy::missing_panics_doc)]
pub fn solve() {
    let input = parse_input(
        &std::fs::read_to_string(crate::input_file_path()).expect("Failed to read input"),
    );
    let input_2 = Barcode::from(
        std::fs::read_to_string(crate::input_file_path())
            .expect("Failed to read input")
            .split('\n')
            .map(|l| l.trim().to_string())
            .collect::<String>()
            .as_str(),
    );

    println!("Part 1: {}", get_required_instructions(&input));

    println!("Part 2: {}", get_required_instructions(&[input_2]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1_1() {
        let input = parse_input("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???");
        assert_eq!(get_required_instructions(&input), 16);
    }

    #[test]
    fn test_2_1() {
        let input =
            Barcode::from("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r");
        assert_eq!(get_required_instructions(&[input]), 16);
    }
}
