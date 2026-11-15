//! Minimal streaming XLSX writer for numeric tables (TDMS -> Excel conversion).
//!
//! Sheet XML is streamed straight into the deflate encoder row by row, so peak memory stays
//! near the compressed output size instead of holding a cell model of the whole table.

use std::fmt::Write as _;
use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::types::RawTable;

/// Excel allows 1,048,576 rows per sheet; one is the header row.
const MAX_DATA_ROWS_PER_SHEET: usize = 1_048_575;
const MAX_COLUMNS: usize = 16_384;
const SHEET_BASE_NAME: &str = "Data";

const CONTENT_TYPES_HEAD: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>"#;

const ROOT_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;

/// Style 0 = default, style 1 = bold (header row).
const STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="2"><font><sz val="11"/><name val="Calibri"/></font><font><b/><sz val="11"/><name val="Calibri"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="2"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/><xf numFmtId="0" fontId="1" fillId="0" borderId="0" xfId="0" applyFont="1"/></cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>"#;

const SHEET_HEAD: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetViews><sheetView workbookViewId="0"><pane ySplit="1" topLeftCell="A2" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews><sheetData>"#;
const SHEET_TAIL: &str = "</sheetData></worksheet>";

/// Writes `raw` as an XLSX workbook: one header row of column names, numeric cells below,
/// non-finite values left empty. Tables taller than Excel's row limit continue on
/// additional sheets (`Data`, `Data (2)`, ...), each with its own header row.
pub fn raw_table_to_xlsx(raw: &RawTable) -> Result<Vec<u8>, String> {
    let num_cols = raw.columns.len();
    if num_cols == 0 {
        return Err("File contains no channels to convert.".to_string());
    }
    if num_cols > MAX_COLUMNS {
        return Err(format!(
            "File has {num_cols} channels; Excel supports at most {MAX_COLUMNS} columns."
        ));
    }

    let sheet_count = raw.row_count.div_ceil(MAX_DATA_ROWS_PER_SHEET).max(1);
    let col_refs: Vec<String> = (0..num_cols).map(column_letters).collect();

    // Rough uncompressed size of the largest sheet; zip64 entries are only needed past 4 GiB.
    let rows_per_sheet = raw.row_count.min(MAX_DATA_ROWS_PER_SHEET) as u64;
    let large = rows_per_sheet * num_cols as u64 * 40 > u64::from(u32::MAX);
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .large_file(large);
    let small_options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let zip_err = |e: zip::result::ZipError| format!("Failed to write XLSX: {e}");
    let io_err = |e: std::io::Error| format!("Failed to write XLSX: {e}");

    let mut content_types = String::from(CONTENT_TYPES_HEAD);
    let mut workbook = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets>"#,
    );
    let mut workbook_rels = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
    );
    for n in 1..=sheet_count {
        let name = if n == 1 {
            SHEET_BASE_NAME.to_string()
        } else {
            format!("{SHEET_BASE_NAME} ({n})")
        };
        let _ = write!(
            content_types,
            r#"<Override PartName="/xl/worksheets/sheet{n}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>"#
        );
        let _ = write!(workbook, r#"<sheet name="{name}" sheetId="{n}" r:id="rId{n}"/>"#);
        let _ = write!(
            workbook_rels,
            r#"<Relationship Id="rId{n}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet{n}.xml"/>"#
        );
    }
    content_types.push_str("</Types>");
    workbook.push_str("</sheets></workbook>");
    let _ = write!(
        workbook_rels,
        r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#,
        sheet_count + 1
    );

    for (path, body) in [
        ("[Content_Types].xml", content_types.as_str()),
        ("_rels/.rels", ROOT_RELS),
        ("xl/workbook.xml", workbook.as_str()),
        ("xl/_rels/workbook.xml.rels", workbook_rels.as_str()),
        ("xl/styles.xml", STYLES),
    ] {
        zip.start_file(path, small_options).map_err(zip_err)?;
        zip.write_all(body.as_bytes()).map_err(io_err)?;
    }

    let mut header = String::from(r#"<row r="1">"#);
    for (col, name) in raw.columns.iter().enumerate() {
        let _ = write!(
            header,
            r#"<c r="{}1" t="inlineStr" s="1"><is><t xml:space="preserve">"#,
            col_refs[col]
        );
        push_xml_escaped(&mut header, name);
        header.push_str("</t></is></c>");
    }
    header.push_str("</row>");

    let mut row_buf = String::with_capacity(num_cols * 32);
    for sheet in 0..sheet_count {
        zip.start_file(format!("xl/worksheets/sheet{}.xml", sheet + 1), options)
            .map_err(zip_err)?;
        zip.write_all(SHEET_HEAD.as_bytes()).map_err(io_err)?;
        zip.write_all(header.as_bytes()).map_err(io_err)?;

        let first = sheet * MAX_DATA_ROWS_PER_SHEET;
        let last = (first + MAX_DATA_ROWS_PER_SHEET).min(raw.row_count);
        for (i, row) in (first..last).enumerate() {
            let excel_row = i + 2;
            row_buf.clear();
            let _ = write!(row_buf, r#"<row r="{excel_row}">"#);
            for (col, data) in raw.data.iter().enumerate() {
                let v = data[row];
                if v.is_finite() {
                    // Debug formatting is the shortest round-trip form and uses exponents
                    // for very large/small magnitudes, both valid xsd:double.
                    let _ = write!(row_buf, r#"<c r="{}{excel_row}"><v>{v:?}</v></c>"#, col_refs[col]);
                }
            }
            row_buf.push_str("</row>");
            zip.write_all(row_buf.as_bytes()).map_err(io_err)?;
        }
        zip.write_all(SHEET_TAIL.as_bytes()).map_err(io_err)?;
    }

    Ok(zip.finish().map_err(zip_err)?.into_inner())
}

/// Zero-based column index -> Excel column letters (0 -> A, 26 -> AA).
fn column_letters(mut idx: usize) -> String {
    let mut out = Vec::new();
    loop {
        out.push(b'A' + (idx % 26) as u8);
        if idx < 26 {
            break;
        }
        idx = idx / 26 - 1;
    }
    out.reverse();
    String::from_utf8(out).expect("ASCII letters")
}

/// Escapes XML text and drops control characters XML 1.0 cannot represent.
fn push_xml_escaped(out: &mut String, s: &str) {
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' | '\n' | '\r' => out.push(ch),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::excel_parser::parse_excel;

    #[test]
    fn test_column_letters() {
        assert_eq!(column_letters(0), "A");
        assert_eq!(column_letters(25), "Z");
        assert_eq!(column_letters(26), "AA");
        assert_eq!(column_letters(701), "ZZ");
        assert_eq!(column_letters(702), "AAA");
        assert_eq!(column_letters(16_383), "XFD");
    }

    #[test]
    fn test_xlsx_round_trips_through_excel_parser() {
        let raw = RawTable {
            columns: vec!["Time [s]".to_string(), "A&B <x>".to_string()],
            data: vec![vec![0.0, 0.5, 1.0], vec![1e-7, f64::NAN, -2.5e20]],
            row_count: 3,
            headerless: false,
        };
        let bytes = raw_table_to_xlsx(&raw).unwrap();
        let back = parse_excel(&bytes, None).unwrap();
        assert_eq!(back.columns, raw.columns);
        assert_eq!(back.row_count, 3);
        assert_eq!(back.data[0], vec![0.0, 0.5, 1.0]);
        assert_eq!(back.data[1][0], 1e-7);
        assert!(back.data[1][1].is_nan());
        assert_eq!(back.data[1][2], -2.5e20);
    }

    #[test]
    fn test_rows_beyond_excel_limit_continue_on_next_sheet() {
        let rows = MAX_DATA_ROWS_PER_SHEET + 3;
        let raw = RawTable {
            columns: vec!["v".to_string()],
            data: vec![(0..rows).map(|i| i as f64).collect()],
            row_count: rows,
            headerless: false,
        };
        let bytes = raw_table_to_xlsx(&raw).unwrap();
        let first = parse_excel(&bytes, Some("Data")).unwrap();
        assert_eq!(first.row_count, MAX_DATA_ROWS_PER_SHEET);
        let second = parse_excel(&bytes, Some("Data (2)")).unwrap();
        assert_eq!(second.columns, vec!["v"]);
        assert_eq!(second.data[0], vec![1_048_575.0, 1_048_576.0, 1_048_577.0]);
    }
}
