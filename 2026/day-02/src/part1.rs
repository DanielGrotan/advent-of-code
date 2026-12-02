#[derive(Copy, Clone)]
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
    fn distance(self, other: Self) -> i32 {
        (other as i32 - self as i32 + 5).rem_euclid(6) + 1
    }
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, distance) = input.trim_end().chars().map(Color::from).fold(
        (Color::Red, 0),
        |(current_color, distance), next_color| {
            (next_color, distance + current_color.distance(next_color))
        },
    );

    Ok(distance.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        assert_eq!("11", process("roygbv")?);
        assert_eq!("30", process("vbgyor")?);
        assert_eq!("35", process("vvvvvv")?);
        Ok(())
    }
}
