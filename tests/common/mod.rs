#![allow(dead_code)]

use binrw::BinRead;
use thm_reader::thm::ThmFile;

pub fn load_thm_raw(rel_path: &str) -> ThmFile {
    load_thm_raw_result(rel_path).unwrap_or_else(|e| {
        panic!(
            "Failed to load ThmFile for 'test_files/{}': {}",
            rel_path, e
        )
    })
}

pub fn load_thm_raw_result(rel_path: &str) -> Result<ThmFile, Box<dyn std::error::Error>> {
    let path = format!("test_files/{}", rel_path);
    let mut f = std::fs::File::open(&path)?;
    Ok(ThmFile::read_le(&mut f)?)
}
