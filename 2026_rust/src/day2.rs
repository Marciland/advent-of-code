#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Waypoint {
    fn distance(self, other: Self) -> u8 {
        if self == other {
            return 6;
        }

        let abs_dif = (self as u8).abs_diff(other as u8);
        if self > other { 6 - abs_dif } else { abs_dif }
    }
}

#[allow(clippy::fallible_impl_from)]
impl From<char> for Waypoint {
    fn from(c: char) -> Self {
        match c {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => panic!("Invalid waypoint character: {c}"),
        }
    }
}

fn travel(waypoints: Vec<Waypoint>) -> usize {
    let mut distance = 0_usize;

    let mut current = Waypoint::Red;
    for waypoint in waypoints {
        distance += current.distance(waypoint) as usize;
        current = waypoint;
    }

    distance
}

fn rearrange(waypoints: &[Waypoint]) -> Vec<Waypoint> {
    let mut rearranged = waypoints.to_vec();

    rearranged.sort();
    let red_count = rearranged
        .iter()
        .filter(|waypoint| **waypoint == Waypoint::Red)
        .count();
    let reds = rearranged.drain(0..red_count).collect::<Vec<Waypoint>>();
    rearranged.extend(reds);
    rearranged.reverse();

    rearranged
}

#[allow(clippy::missing_panics_doc)]
pub fn solve() {
    let input = std::fs::read_to_string(crate::input_file_path())
        .expect("Failed to read input file")
        .chars()
        .map(Waypoint::from)
        .collect::<Vec<Waypoint>>();
    let rearranged_input = rearrange(&input);

    println!("Part 1: {}", travel(input));

    println!("Part 2: {}", travel(rearranged_input));
}
