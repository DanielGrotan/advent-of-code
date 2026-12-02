#[derive(Copy, Clone, Hash, Eq, PartialEq)]
#[repr(usize)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => unreachable!(),
        }
    }
}

impl Color {
    const ALL: [Color; 6] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];

    fn distance(self, other: Self) -> i32 {
        (other as i32 - self as i32 + 5).rem_euclid(6) + 1
    }
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut counts = [0; 6];

    for color in input.trim_end().chars().map(Color::from) {
        counts[color as usize] += 1;
    }

    let mut current_color = Color::Red;
    let mut distance = 0;

    loop {
        let count = &mut counts[current_color as usize];

        distance += *count * 6;
        *count = 0;

        let Some((move_distance, next_color)) = Color::ALL
            .into_iter()
            .filter(|&color| counts[color as usize] > 0)
            .map(|color| (current_color.distance(color), color))
            .max_by_key(|&(distance, _)| distance)
        else {
            break;
        };

        distance += move_distance;
        current_color = next_color;
        counts[current_color as usize] -= 1;
    }

    Ok(distance.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        assert_eq!("32", process("rybryb")?);
        assert_eq!("33", process("vrvbvg")?);
        assert_eq!("55", process("groovyyoyo")?);
        assert_eq!("103", process("roygbvroygbvroygbv")?);
        Ok(())
    }
}
