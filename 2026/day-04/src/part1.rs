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
    let total: usize = input
        .lines()
        .map(str::as_bytes)
        .filter_map(|barcode| {
            (1..=barcode.len()).find(|&len| is_prefix(len, barcode))
        })
        .sum();

    Ok(total.to_string())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("rgbrgbrgbr", "3")]
    #[case("?rv", "2")]
    #[case("o??v???y", "5")]
    #[case("??bg?v??", "4")]
    #[case("??b?????", "1")]
    #[case("???", "1")]
    #[case(
        "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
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
