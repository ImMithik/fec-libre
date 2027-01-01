// SPDX-License-Identifier: CECILL-2.1
/// XML's own declaration controls decoding, independently of text-file settings.
pub fn decode(bytes: &[u8]) -> Result<(String, String), String> {
    let utf16 = if bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[b'<', 0]) {
        Some(true)
    } else if bytes.starts_with(&[0xfe, 0xff]) || bytes.starts_with(&[0, b'<']) {
        Some(false)
    } else {
        None
    };
    if let Some(le) = utf16 {
        let body = if bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[0xfe, 0xff]) {
            &bytes[2..]
        } else {
            bytes
        };
        if body.len() % 2 != 0 {
            return Err("Nombre d’octets UTF-16 invalide.".into());
        }
        let units: Vec<_> = body
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| {
                if le {
                    u16::from_le_bytes([p[0], p[1]])
                } else {
                    u16::from_be_bytes([p[0], p[1]])
                }
            })
            .collect();
        let text = String::from_utf16(&units).map_err(|_| "Séquence UTF-16 invalide.")?;
        let encoding = if le { "UTF-16LE" } else { "UTF-16BE" };
        if let Some(declared) = declaration(&text)
            && !declared.eq_ignore_ascii_case("UTF-16")
            && !declared.eq_ignore_ascii_case(encoding)
        {
            return Err("La déclaration XML contredit l’encodage UTF-16 détecté.".into());
        }
        return Ok((text, encoding.into()));
    }
    let bom = bytes.starts_with(&[0xef, 0xbb, 0xbf]);
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes);
    let prefix = String::from_utf8_lossy(&bytes[..bytes.len().min(1024)]);
    let declared = declaration(&prefix).unwrap_or_else(|| "UTF-8".into());
    let lower = declared.to_ascii_lowercase();
    if bom && lower != "utf-8" {
        return Err("Le BOM UTF-8 contredit la déclaration XML.".into());
    }
    let text = match lower.as_str() {
        "utf-8" | "us-ascii" => {
            if lower == "us-ascii" && !bytes.is_ascii() {
                return Err("Octets non ASCII dans un document déclaré US-ASCII.".into());
            }
            String::from_utf8(bytes.to_vec()).map_err(|_| "Octets XML invalides en UTF-8.")?
        }
        "iso-8859-1" => bytes.iter().map(|&b| char::from(b)).collect(),
        "windows-1252" | "iso-8859-15" => {
            let enc = if lower == "windows-1252" {
                encoding_rs::WINDOWS_1252
            } else {
                encoding_rs::ISO_8859_15
            };
            let (s, errors) = enc.decode_without_bom_handling(bytes);
            if errors {
                return Err("Octets invalides pour l’encodage XML déclaré.".into());
            }
            s.into_owned()
        }
        _ => {
            return Err(format!(
                "Encodage XML non pris en charge : {declared}. Utilisez UTF-8, UTF-16, ISO-8859-1, ISO-8859-15 ou Windows-1252."
            ));
        }
    };
    Ok((text, declared))
}
fn declaration(text: &str) -> Option<String> {
    let declaration = text.strip_prefix("<?xml")?.split_once("?>")?.0;
    let (_, after) = declaration.split_once("encoding")?;
    let after = after.trim_start().strip_prefix('=')?.trim_start();
    let quote = after.chars().next()?;
    if !matches!(quote, '\'' | '"') {
        return None;
    }
    Some(after[1..].split(quote).next()?.to_owned())
}
