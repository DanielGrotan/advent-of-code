use itertools::Itertools;

fn is_prefix(len: usize, barcode: &[u8]) -> bool {
    barcode
        .chunks(len)
        .skip(1)
        .try_fold(barcode[..len].to_owned(), |mut prefix, chunk| {
            for (p, &c) in prefix.iter_mut().zip(chunk) {
                if c == b'?' {
                    continue;
                }

                if *p == b'?' {
                    *p = c;
                } else if *p != c {
                    return None;
                }
            }

            Some(prefix)
        })
        .is_some()
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let input = input
        .bytes()
        .filter(|c| !c.is_ascii_whitespace())
        .collect_vec();

    let total = (1..=input.len())
        .find(|&len| is_prefix(len, &input))
        .unwrap();

    Ok(total.to_string())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(
        "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r",
        "16"
    )]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
