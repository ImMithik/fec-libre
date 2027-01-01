// SPDX-License-Identifier: CECILL-2.1
use bigdecimal::BigDecimal;
use std::str::FromStr;

/// Eight ASCII digits and a real Gregorian date. Does not accept historical lax dates.
pub(crate) fn date(value: &str) -> bool {
    let b = value.as_bytes();
    if b.len() != 8 || !b.iter().all(u8::is_ascii_digit) {
        return false;
    }
    let y = value[..4].parse::<u32>().unwrap_or(0);
    let m = value[4..6].parse::<u32>().unwrap_or(0);
    let d = value[6..].parse::<u32>().unwrap_or(0);
    let leap = y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    y > 0 && d > 0 && d <= days
}
#[derive(Debug, PartialEq)]
pub(crate) enum AmountError {
    Syntax,
    Limit,
}
/// Exact decimal input, no float conversions or scientific notation.
pub(crate) fn amount(value: &str) -> Result<BigDecimal, AmountError> {
    if value.is_empty() {
        return Ok(BigDecimal::from(0));
    }
    if value.len() > 128 {
        return Err(AmountError::Limit);
    }
    let unsigned = value.strip_prefix(['+', '-']).unwrap_or(value);
    let mut parts = unsigned.split(',');
    let whole = parts.next().unwrap_or("");
    let fraction = parts.next();
    if whole.is_empty()
        || !whole.bytes().all(|c| c.is_ascii_digit())
        || parts.next().is_some()
        || fraction.is_some_and(|s| s.is_empty() || !s.bytes().all(|c| c.is_ascii_digit()))
    {
        return Err(AmountError::Syntax);
    }
    BigDecimal::from_str(&value.replace(',', ".")).map_err(|_| AmountError::Syntax)
}
