// SPDX-License-Identifier: CECILL-2.1
/// Calendar-day comparison. XML times and timezones are deliberately not inferred
/// as instants: date-only fields have no timezone. This is a day-level check.
pub fn day(value: &str, xml: bool) -> Option<u32> {
    let value = value.trim();
    let normalized = if xml {
        let prefix = value.get(..10)?;
        if prefix.as_bytes()[4] != b'-' || prefix.as_bytes()[7] != b'-' {
            return None;
        }
        prefix.replace('-', "")
    } else {
        value.to_owned()
    };
    crate::values::date(&normalized).then(|| normalized.parse().unwrap())
}
