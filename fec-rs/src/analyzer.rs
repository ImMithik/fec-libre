// SPDX-License-Identifier: CECILL-2.1
use crate::{Options, Report};
use std::{
    fs::File,
    io::{BufRead, BufReader, Cursor, Read},
    path::Path,
};
pub fn analyze_path(path: impl AsRef<Path>, options: &Options) -> Report {
    let path = path.as_ref();
    let name = path.to_string_lossy();
    match File::open(path) {
        Ok(file) => analyze(BufReader::new(file), &name, options),
        Err(e) => {
            let mut r = Report::new(&name, options);
            r.incomplete(
                "INPUT_IO",
                None,
                format!("Impossible de lire le fichier : {e}"),
            );
            r.finish()
        }
    }
}
/// Detect XML by extension or initial markup; replay every inspected byte unchanged.
pub fn analyze<R: BufRead>(mut reader: R, name: &str, options: &Options) -> Report {
    let mut prefix = Vec::new();
    if let Err(e) = reader.by_ref().take(128).read_to_end(&mut prefix) {
        let mut r = Report::new(name, options);
        r.incomplete("INPUT_READ", None, e.to_string());
        return r.finish();
    }
    let xml = Path::new(name)
        .extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("xml"))
        || prefix
            .strip_prefix(&[0xef, 0xbb, 0xbf])
            .unwrap_or(&prefix)
            .iter()
            .copied()
            .find(|b| !b.is_ascii_whitespace())
            == Some(b'<')
        || prefix.starts_with(&[0xff, 0xfe, b'<', 0])
        || prefix.starts_with(&[0xfe, 0xff, 0, b'<'])
        || prefix.starts_with(&[0, b'<'])
        || prefix.starts_with(&[b'<', 0]);
    let stream = BufReader::new(Cursor::new(prefix).chain(reader));
    if xml {
        crate::xml::analyze(stream, name, options)
    } else {
        crate::text::analyze(stream, name, options)
    }
}
