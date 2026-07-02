mod common;

use binrw::{BinRead, BinWrite};
use std::io::Cursor;
use thm_reader::thm::ThmFile;

// ── Binary roundtrip tests ────────────────────────────────────────────────────
//
// These parse a `.thm` file, serialize the parsed `ThmFile` straight back to
// bytes, and re-parse — verifying the binary read/write path is self-consistent.

#[test]
fn blank_roundtrip_preserves_title_and_library() {
    let original_bytes = include_bytes!("../test_files/File/blank_file.thm");
    let thm_orig = ThmFile::read_le(&mut Cursor::new(original_bytes)).unwrap();

    let mut buffer = Cursor::new(Vec::new());
    thm_orig.write_le(&mut buffer).unwrap();
    let thm_new = ThmFile::read_le(&mut Cursor::new(buffer.into_inner())).unwrap();

    assert_eq!(
        thm_orig.header.file_info.title.text,
        thm_new.header.file_info.title.text
    );
    assert_eq!(
        thm_orig.library.materials.len(),
        thm_new.library.materials.len()
    );
}

#[test]
fn nocav_roundtrip_preserves_polygon_count() {
    let raw = common::load_thm_raw("Geometry/poly_nocav.thm");

    let mut buffer = Cursor::new(Vec::new());
    raw.write_le(&mut buffer).unwrap();
    let thm_out = ThmFile::read_le(&mut Cursor::new(buffer.into_inner())).unwrap();

    assert_eq!(thm_out.header.file_info.title.text, "example title");
    assert_eq!(
        thm_out.header.file_config.num_polygons as usize,
        thm_out.polygons.len()
    );
    assert_eq!(thm_out.polygons.len(), raw.polygons.len());
}
