use crate::error::{ProbeError, ProbeResult};

pub fn wrap_line(line: &str, width: usize) -> ProbeResult<Vec<String>> {
    if width == 0 {
        return Err(ProbeError::WidthUnavailable);
    }

    let mut lines = Vec::new();
    let mut current = String::new();

    for word in line.split_whitespace() {
        let word_len = word.chars().count();
        if word_len > width {
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            push_long_word(word, width, &mut lines, &mut current);
            continue;
        }

        let separator = usize::from(!current.is_empty());
        if current.chars().count() + separator + word_len <= width {
            if separator == 1 {
                current.push(' ');
            }
            current.push_str(word);
        } else {
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            current.push_str(word);
        }
    }

    if !current.is_empty() {
        lines.push(current);
    }

    Ok(lines)
}

fn push_long_word(word: &str, width: usize, lines: &mut Vec<String>, current: &mut String) {
    let mut chunk = String::new();
    for ch in word.chars() {
        chunk.push(ch);
        if chunk.chars().count() == width {
            lines.push(std::mem::take(&mut chunk));
        }
    }
    if !chunk.is_empty() {
        current.push_str(&chunk);
    }
}

pub fn wrap_text(text: &str, width: usize) -> ProbeResult<Vec<String>> {
    let mut lines = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            lines.push(String::new());
        } else {
            lines.extend(wrap_line(line, width)?);
        }
    }
    Ok(lines)
}
