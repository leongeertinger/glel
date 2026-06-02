use crate::error::CustomError;

pub fn output_highlighted_word(
    pattern: &str,
    line: &str,
    row_num: usize,
) -> Result<(), CustomError> {
    let pattern = pattern.to_lowercase();

    let words: Vec<String> = line
        .split_whitespace()
        .map(|word: &str| -> Result<String, CustomError> {
            if let Some(index) = word.to_lowercase().find(&pattern) {
                let end = index + pattern.len();

                let before = &word
                    .get(..index)
                    .ok_or_else(|| CustomError(format!("Error getting index {index}")))?;
                let macthed = &word
                    .get(index..end)
                    .ok_or_else(|| CustomError(format!("Error getting index {index}..{end}")))?;
                let after = &word
                    .get(end..)
                    .ok_or_else(|| CustomError(format!("Error getting index {end}")))?;

                Ok(format!("{before}\x1b[31m{macthed}\x1b[0m{after}"))
            } else {
                Ok(word.to_string())
            }
        })
        .collect::<Result<Vec<String>, CustomError>>()?;

    println!("{}: {}", row_num, words.join(" "));
    Ok(())
}
