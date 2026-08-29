pub mod error;
pub mod wrap;

use crate::error::{ProbeError, ProbeResult};
use std::env;
use std::io::{Read, Write};
use std::process::Command;

pub const DEFAULT_FALLBACK: usize = 80;

pub fn parse_positive(raw: &str, flag: &'static str) -> ProbeResult<usize> {
    let value = raw
        .trim()
        .parse::<usize>()
        .map_err(|_| ProbeError::InvalidNumber {
            flag,
            value: raw.to_string(),
        })?;
    if value == 0 {
        return Err(ProbeError::InvalidNumber {
            flag,
            value: raw.to_string(),
        });
    }
    Ok(value)
}

pub fn resolve_width(explicit: Option<usize>, fallback: usize) -> ProbeResult<usize> {
    if let Some(width) = explicit {
        return Ok(width);
    }
    if let Some(width) = env::var("COLUMNS")
        .ok()
        .and_then(|value| parse_positive(&value, "COLUMNS").ok())
    {
        return Ok(width);
    }
    if let Some(width) = probe_stty() {
        return Ok(width);
    }
    if fallback == 0 {
        return Err(ProbeError::WidthUnavailable);
    }
    Ok(fallback)
}

fn probe_stty() -> Option<usize> {
    let output = Command::new("stty").arg("size").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    let mut parts = text.split_whitespace();
    let _rows = parts.next()?;
    let cols = parts.next()?;
    cols.parse::<usize>().ok().filter(|width| *width > 0)
}

pub fn wrap_reader<R: Read, W: Write>(
    mut reader: R,
    mut writer: W,
    width: usize,
) -> ProbeResult<()> {
    let mut input = String::new();
    reader.read_to_string(&mut input)?;
    for line in wrap::wrap_text(&input, width)? {
        writeln!(writer, "{line}")?;
    }
    Ok(())
}
