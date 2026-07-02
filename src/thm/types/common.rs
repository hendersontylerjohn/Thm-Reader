use binrw::binrw;
use serde::Serialize;

#[binrw]
#[brw(little)]
#[derive(Debug, Serialize)]
pub struct PascalWideString {
    #[br(temp, assert(_header == [0xFF, 0xFE, 0xFF]))] // 3 byte header
    #[bw(calc = [0xFF, 0xFE, 0xFF])]
    _header: [u8; 3],

    pub length: u8,

    #[br(
        count = length,
        map = |chars: Vec<u16>| String::from_utf16_lossy(&chars)
    )]
    #[bw(
        map = |s: &String| s.encode_utf16().collect::<Vec<u16>>(),
    )]
    pub text: String,
}

impl PascalWideString {
    pub fn new(s: &str) -> Self {
        // The wire format stores a u8 length counting UTF-16 code units, not Unicode
        // scalar values. Non-BMP chars (U+10000+) occupy two UTF-16 code units.
        // chars().count() would under-count the length for such strings and desync
        // any downstream reader.
        let utf16_len = s.encode_utf16().count();
        debug_assert!(
            utf16_len <= 255,
            "PascalWideString truncation: '{s}' encodes to {utf16_len} UTF-16 code units, max 255"
        );
        Self {
            length: utf16_len.min(255) as u8,
            text: s.to_string(),
        }
    }
}

#[binrw]
#[brw(little)]
#[derive(Debug, Serialize)]
pub struct SentinelString {
    #[br(temp, assert(_header == [0xFF, 0xFF]))]
    #[bw(calc = [0xFF, 0xFF])]
    _header: [u8; 2],

    pub type_id: u16,
    pub length: u16,

    #[br(count = length, map = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).into_owned())]
    #[bw(map = |s: &String| s.as_bytes().to_vec())]
    pub text: String,
}

impl SentinelString {
    /// Creates a new SentinelString with a default or specified type_id
    pub fn new(s: &str, type_id: u16) -> Self {
        Self {
            type_id,
            length: s.len() as u16,
            text: s.to_string(),
        }
    }
}

#[binrw(little)]
#[derive(Debug, Serialize)]
pub struct Vertex {
    pub x: f32,
    pub y: f32,
}

impl Vertex {
    pub fn from_coords(x: f64, y: f64) -> Self {
        Self {
            x: x as f32,
            y: y as f32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use binrw::BinRead;
    use std::io::Cursor;

    #[test]
    fn test_read_pascal_string() {
        let hex_data = hex_literal::hex!(
            "FF FE FF 10 63 00 72 00 65 00 61 00 74 00 65 00 64 00 20 00 62 00 79 00 20 00 74 00 79 00 6C 00 65 00 72 00"
        );

        let mut reader = Cursor::new(hex_data);
        let parsed = PascalWideString::read_le(&mut reader).unwrap();

        println!("Parsed string: {:?}", parsed.text);
        assert_eq!(parsed.text, "created by tyler");
    }

    #[test]
    fn test_write_pascal_string() {
        use binrw::BinWrite;
        use std::io::Cursor;

        let input_text = "created by tyler";

        let pas_string = PascalWideString::new(input_text);

        let mut writer = Cursor::new(Vec::new());

        pas_string.write_le(&mut writer).unwrap();

        let result_bytes = writer.into_inner();

        let expected_results = hex_literal::hex!(
                "FF FE FF 10 63 00 72 00 65 00 61 00 74 00 65 00 64 00 20 00 62 00 79 00 20 00 74 00 79 00 6C 00 65 00 72 00"
            );
        assert_eq!(&result_bytes, &expected_results);
    }

    #[test]
    fn test_read_sentinel() {
        let hex_data =
            hex_literal::hex!("FF FF 02 00 0D 00 43 50 6F 6C 79 4D 61 74 65 72 69 61 6C");
        let mut reader = Cursor::new(hex_data);
        let parsed = SentinelString::read_le(&mut reader).unwrap();
        assert_eq!(parsed.text, "CPolyMaterial");

        println!("Parsed string: {:?}", parsed.text)
    }

    #[test]
    fn test_write_sentinel() {
        use binrw::BinWrite;
        use std::io::Cursor;

        let input_text = "CPolyMaterial";

        let sen_string = SentinelString::new(input_text, 2);

        let mut writer = Cursor::new(Vec::new());

        sen_string.write_le(&mut writer).unwrap();

        let result_bytes = writer.into_inner();

        let expected_results =
            hex_literal::hex!("FF FF 02 00 0D 00 43 50 6F 6C 79 4D 61 74 65 72 69 61 6C");
        assert_eq!(&result_bytes, &expected_results);
    }
}
