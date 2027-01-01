use crate::Trouble;
use crate::marks::{Mark, Marks, value};
use crate::paper::{Paper, Writer};
use std::collections::BTreeMap;
use std::io::{Cursor, Read};
use zip::ZipArchive;

const LARGEST: u64 = 64 * 1024 * 1024;
const LOCKED: [u8; 4] = [0xd0, 0xcf, 0x11, 0xe0];
const MOST_SPACES: usize = 200;

type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;

fn archive(bytes: &[u8]) -> Result<Archive<'_>, Trouble> {
    if bytes.starts_with(&LOCKED) {
        return Err(Trouble::Locked);
    }
    ZipArchive::new(Cursor::new(bytes)).map_err(|_| Trouble::Broken)
}

fn member(archive: &mut Archive, name: &str) -> Result<String, Trouble> {
    let file = archive.by_name(name).map_err(|_| Trouble::Broken)?;
    let mut bytes = Vec::new();
    let read = file.take(LARGEST + 1).read_to_end(&mut bytes);
    read.map_err(|_| Trouble::Broken)?;
    if bytes.len() as u64 > LARGEST {
        return Err(Trouble::Large);
    }
    String::from_utf8(bytes).map_err(|_| Trouble::Broken)
}

fn named_level(name: &str) -> Option<u8> {
    let name = name.to_lowercase();
    if name == "title" {
        return Some(1);
    }
    let number = name.strip_prefix("heading")?.trim().parse().ok()?;
    (1..=9).contains(&number).then_some(number)
}

fn outline(rest: &str) -> Option<u8> {
    let level: u8 = value(rest, "w:val")?.parse().ok()?;
    (level < 9).then_some(level + 1)
}

fn styles(text: &str) -> BTreeMap<String, u8> {
    let mut levels = BTreeMap::new();
    let mut own = None;
    for mark in Marks::new(text) {
        match mark {
            Mark::Open {
                name: "w:style",
                rest,
                ..
            } => {
                own = value(rest, "w:styleId");
            }
            Mark::Close("w:style") => own = None,
            Mark::Open { name, rest, .. } => {
                let level = match name {
                    "w:name" => value(rest, "w:val").and_then(|name| named_level(&name)),
                    "w:outlineLvl" => outline(rest),
                    _ => None,
                };
                if let (Some(own), Some(level)) = (&own, level) {
                    levels.entry(own.clone()).or_insert(level);
                }
            }
            _ => {}
        }
    }
    levels
}

pub fn docx(bytes: &[u8]) -> Result<Paper, Trouble> {
    let mut archive = archive(bytes)?;
    let text = member(&mut archive, "word/document.xml")?;
    let styles = styles(&member(&mut archive, "word/styles.xml").unwrap_or_default());
    let mut writer = Writer::default();
    let (mut is_text, mut hidden) = (false, 0_usize);
    for mark in Marks::new(&text) {
        match mark {
            Mark::Open {
                name: "w:del" | "w:moveFrom" | "mc:Fallback",
                is_empty: false,
                ..
            } => hidden += 1,
            Mark::Close("w:del" | "w:moveFrom" | "mc:Fallback") => {
                hidden = hidden.saturating_sub(1);
            }
            _ if hidden > 0 => {}
            Mark::Text(text) if is_text => writer.text(&text.replace('\n', " ")),
            Mark::Text(_) => {}
            Mark::Open {
                name,
                rest,
                is_empty,
            } => match name {
                "w:t" => is_text = !is_empty,
                "w:p" => writer.end(),
                "w:pStyle" => {
                    let own = value(rest, "w:val").unwrap_or_default();
                    if let Some(level) = styles.get(&own).copied().or_else(|| named_level(&own)) {
                        writer.head(level);
                    }
                }
                "w:outlineLvl" => {
                    if let Some(level) = outline(rest) {
                        writer.head(level);
                    }
                }
                "w:numPr" => writer.item(),
                "w:tab" => writer.text(" "),
                "w:br" | "w:cr" => writer.text("\n"),
                "w:noBreakHyphen" => writer.text("-"),
                "w:tbl" => writer.table(),
                _ => {}
            },
            Mark::Close(name) => match name {
                "w:t" => is_text = false,
                "w:p" => writer.end(),
                "w:tc" => writer.cell(),
                "w:tr" => writer.row(),
                "w:tbl" => writer.end_table(),
                _ => {}
            },
        }
    }
    Ok(writer.finish())
}

const UNSEEN: [&str; 6] = [
    "text:tracked-changes",
    "office:annotation",
    "text:note",
    "office:forms",
    "text:table-of-content",
    "text:sequence-decls",
];

pub fn odt(bytes: &[u8]) -> Result<Paper, Trouble> {
    let mut archive = archive(bytes)?;
    let manifest = member(&mut archive, "META-INF/manifest.xml").unwrap_or_default();
    if manifest.contains("encryption-data") {
        return Err(Trouble::Locked);
    }
    let text = member(&mut archive, "content.xml")?;
    let mut writer = Writer::default();
    let mut hidden = 0_usize;
    let mut deep = 0_usize;
    for mark in Marks::new(&text) {
        match mark {
            Mark::Open { name, is_empty, .. } if UNSEEN.contains(&name) => {
                hidden += usize::from(!is_empty);
            }
            Mark::Close(name) if UNSEEN.contains(&name) => hidden = hidden.saturating_sub(1),
            _ if hidden > 0 => {}
            Mark::Text(text) if deep > 0 => writer.text(&text.replace('\n', " ")),
            Mark::Text(_) => {}
            Mark::Open {
                name,
                rest,
                is_empty,
            } => match name {
                "text:h" => {
                    let level = value(rest, "text:outline-level");
                    writer.head(level.and_then(|level| level.parse().ok()).unwrap_or(1));
                    deep += usize::from(!is_empty);
                }
                "text:p" => {
                    writer.end();
                    if value(rest, "text:style-name").as_deref() == Some("Title") {
                        writer.head(1);
                    }
                    deep += usize::from(!is_empty);
                }
                "text:list-item" => writer.item(),
                "text:s" => {
                    let count = value(rest, "text:c").and_then(|count| count.parse().ok());
                    writer.text(&" ".repeat(count.unwrap_or(1).min(MOST_SPACES)));
                }
                "text:tab" => writer.text(" "),
                "text:line-break" => writer.text("\n"),
                "table:table" => writer.table(),
                _ => {}
            },
            Mark::Close(name) => match name {
                "text:h" | "text:p" => {
                    deep = deep.saturating_sub(1);
                    writer.end();
                }
                "table:table-cell" => writer.cell(),
                "table:table-row" => writer.row(),
                "table:table" => writer.end_table(),
                _ => {}
            },
        }
    }
    Ok(writer.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    fn packed(files: &[(&str, &str)]) -> Vec<u8> {
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, text) in files {
            let options = SimpleFileOptions::default();
            writer.start_file(*name, options).unwrap();
            writer.write_all(text.as_bytes()).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn a_word_file_is_read_with_its_headings() {
        let styles = "<w:styles><w:style w:styleId=\"berschrift2\"><w:name w:val=\"heading 2\"/></w:style></w:styles>";
        let text = "<w:document><w:body><w:p><w:pPr><w:pStyle w:val=\"berschrift2\"/></w:pPr><w:r><w:t>The Marsh</w:t></w:r></w:p>\
            <w:p><w:r><w:t xml:space=\"preserve\">It is </w:t></w:r><w:del><w:r><w:delText>dry</w:delText><w:t>dry</w:t></w:r></w:del><w:r><w:t>wet.</w:t></w:r></w:p>\
            <w:p><w:pPr><w:numPr><w:ilvl w:val=\"0\"/></w:numPr></w:pPr><w:r><w:t>Ilse</w:t></w:r></w:p>\
            <w:tbl><w:tr><w:tc><w:p><w:r><w:t>Name</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>Age</w:t></w:r></w:p></w:tc></w:tr>\
            <w:tr><w:tc><w:p><w:r><w:t>Corin</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>51</w:t></w:r></w:p></w:tc></w:tr></w:tbl>\
            </w:body></w:document>";
        let bytes = packed(&[("word/document.xml", text), ("word/styles.xml", styles)]);
        assert_eq!(
            docx(&bytes).unwrap().page(),
            "## The Marsh\n\nIt is wet.\n\n- Ilse\n\nName: Corin; Age: 51"
        );
    }

    #[test]
    fn a_libreoffice_file_is_read_with_its_headings() {
        let text = "<office:document-content><office:body><office:text><text:sequence-decls><text:p>no</text:p></text:sequence-decls>\n\
            <text:h text:outline-level=\"2\">The<text:s text:c=\"2\"/>Marsh</text:h>\n<text:p>It is <text:span>wet</text:span>.<text:note><text:p>why</text:p></text:note></text:p>\n\
            <text:list><text:list-item><text:p>Ilse</text:p></text:list-item></text:list></office:text></office:body></office:document-content>";
        let bytes = packed(&[("content.xml", text)]);
        assert_eq!(
            odt(&bytes).unwrap().page(),
            "## The Marsh\n\nIt is wet.\n\n- Ilse"
        );
    }

    #[test]
    fn a_strange_archive_is_told_and_nothing_is_written() {
        let bytes = packed(&[("../../word/document.xml", "<w:t>x</w:t>")]);
        assert_eq!(docx(&bytes), Err(Trouble::Broken));
        assert_eq!(odt(&bytes), Err(Trouble::Broken));
        assert_eq!(docx(&LOCKED), Err(Trouble::Locked));
        let locked = packed(&[
            ("META-INF/manifest.xml", "<manifest:encryption-data/>"),
            ("content.xml", "x"),
        ]);
        assert_eq!(odt(&locked), Err(Trouble::Locked));
    }

    #[test]
    fn a_packed_file_can_not_grow_without_end() {
        let long = " ".repeat(usize::try_from(LARGEST).unwrap() + 10);
        let bytes = packed(&[("word/document.xml", &long)]);
        assert!(bytes.len() < 1_000_000);
        assert_eq!(docx(&bytes), Err(Trouble::Large));
    }
}
