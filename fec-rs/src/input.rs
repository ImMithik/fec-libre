// SPDX-License-Identifier: CECILL-2.1
use crate::Encoding;
use std::io::{self, BufRead};

/// Bounded, streaming physical lines; CRLF is one boundary, including across buffers.
pub(crate) struct Lines<R> {
    reader: R,
    skip_lf: bool,
    max: usize,
}
impl<R: BufRead> Lines<R> {
    pub fn new(reader: R, max: usize) -> Self {
        Self {
            reader,
            skip_lf: false,
            max,
        }
    }
    pub fn next(&mut self) -> io::Result<Option<Vec<u8>>> {
        let mut line = Vec::new();
        loop {
            let buffer = self.reader.fill_buf()?;
            if buffer.is_empty() {
                return Ok((!line.is_empty()).then_some(line));
            }
            if self.skip_lf {
                self.skip_lf = false;
                if buffer[0] == b'\n' {
                    self.reader.consume(1);
                    continue;
                }
            }
            let boundary = buffer.iter().position(|b| *b == b'\r' || *b == b'\n');
            let len = boundary.unwrap_or(buffer.len());
            if len > self.max.saturating_sub(line.len()) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Ligne trop longue : limite de lecture atteinte.",
                ));
            }
            line.extend_from_slice(&buffer[..len]);
            if let Some(pos) = boundary {
                self.skip_lf = buffer[pos] == b'\r';
                self.reader.consume(pos + 1);
                return Ok(Some(line));
            }
            self.reader.consume(len);
        }
    }
}
pub(crate) fn decode(bytes: &[u8], encoding: Encoding) -> Result<String, &'static str> {
    match encoding {
        Encoding::Utf8 => String::from_utf8(bytes.to_vec())
            .map_err(|_| "Octets invalides en UTF-8. Sélectionnez l’encodage réel du fichier."),
        Encoding::Windows1252 | Encoding::Iso885915 => {
            let enc = if encoding == Encoding::Windows1252 {
                encoding_rs::WINDOWS_1252
            } else {
                encoding_rs::ISO_8859_15
            };
            let (s, errors) = enc.decode_without_bom_handling(bytes);
            if errors {
                Err("Octets invalides pour l’encodage sélectionné.")
            } else {
                Ok(s.into_owned())
            }
        }
    }
}
