use std::collections::HashMap;

use itertools::Itertools;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut result = HashMap::new();
    for line in input.lines() {
        result
            .entry(line)
            .and_modify(|entry| *entry += 1)
            .or_insert(1);
    }

    let mut it = result.iter().sorted_by_key(|entry| entry.1).rev();
    let a = it.next().unwrap().0.parse::<usize>().unwrap();
    let b = it.next().unwrap().0.parse::<usize>().unwrap();
    let c = it.next().unwrap().0.parse::<usize>().unwrap();

    Ok((a * b * c).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
        assert_eq!("186276", process(input)?);
        Ok(())
    }
}
