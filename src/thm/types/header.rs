use super::common::PascalWideString;
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little, magic = b"\x33\xBB")]
pub struct ThmHeader {
    pub file_setup: FileSetup,   // Cursor, origin, etc.
    pub file_info: FileInfo,     // Title, created by, etc.
    pub file_config: FileConfig, // Flags, polygon count, etc.
}

impl ThmHeader {
    pub fn new(
        title: &str,
        company: &str,
        client: &str,
        version: &str,
        profile: &str,
        author: &str,
        num_polygons: i16,
        has_glazing: bool,
    ) -> Self {
        Self {
            file_setup: FileSetup::new(has_glazing),
            file_info: FileInfo::new(title, author, company, client, version, profile),
            file_config: FileConfig::new(&num_polygons),
        }
    }
}

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct FileSetup {
    pub horizontal_size: i32,
    pub vert_size: i32,
    pub cursor_x: f32,
    pub cursor_y: f32,

    pub unknown_string: PascalWideString,

    // Block 1
    pub u1: i16,
    pub u2: i16,
    pub origin_x: f32,
    pub origin_y: f32,
    pub u5: f32,
    pub u6: f32,
    pub boundary_check_complete: i16,
    pub u8_: f32,
    pub u9: f32,
    pub u10: i16,
    pub u11: f32,

    // Block 2
    pub u21: i16,
    pub u22: i16,
    pub u23: i16,
    pub u24: i16,
    pub u25: f32,
    pub u26: i16,
    pub u27: i16,
    pub cr_flag: i16,
    pub u28: i16,
    pub u29: f32,
    pub created_at: i32,
    pub u30: f32,
    pub u31: f32,
    pub edited_at: i32,
    pub u33: f32,
}

impl FileSetup {
    fn new(_has_glazing: bool) -> Self {
        // Hex 0A 00 00 80 as an f32
        let special_float = f32::from_bits(0x8000000A);

        Self {
            horizontal_size: 5000,
            vert_size: 5000,
            cursor_x: 250.0,
            cursor_y: 250.0,
            unknown_string: PascalWideString::new(""),

            // Block 1 Defaults
            u1: -1, // 0xFF
            u2: 0,  // 0x00
            origin_x: 250.0,
            origin_y: 250.0,
            u5: 0.1,
            u6: 1.0,
            boundary_check_complete: 1,
            u8_: 250.0,
            u9: 250.0,
            u10: 2,
            u11: 1.0,

            // Block 2 Defaults
            u21: -1, // 0xFF
            u22: 1,  // 0x01
            u23: 0,
            u24: 6,
            u25: 10.0,
            u26: 1,
            u27: 5,
            cr_flag: 0,
            u28: 0,
            u29: special_float,
            created_at: 0, // Should be set at runtime
            u30: 0.0,
            u31: special_float,
            edited_at: 0, // Should be set at runtime
            u33: 0.0,
        }
    }
}

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct FileInfo {
    pub title: PascalWideString,
    pub created_by: PascalWideString,
    pub company: PascalWideString,
    pub client: PascalWideString,
    pub version: PascalWideString,
    pub profile_type: PascalWideString,
}

impl FileInfo {
    pub fn new(
        title: &str,
        author: &str,
        company: &str,
        client: &str,
        version: &str,
        profile: &str,
    ) -> Self {
        Self {
            title: PascalWideString::new(title),
            created_by: PascalWideString::new(author),
            company: PascalWideString::new(company),
            client: PascalWideString::new(client),
            version: PascalWideString::new(version),
            profile_type: PascalWideString::new(profile),
        }
    }
}

#[binrw]
#[derive(Debug, Serialize, Clone)]
#[brw(little)]
pub struct FileConfig {
    pub u25: i16,
    pub u26: i16,
    pub u27: f32,
    pub u28: f32,
    pub u30: f32,
    pub u31_1: f32,
    pub u31_2: f32,
    pub u31_3: f32,
    pub u31_4: f32,
    pub u32: i16,
    pub u33: [u8; 3], // 3 bytes
    pub u29: i16,
    pub u34: f32,

    #[br(if(u33[1] == 0x02))]
    pub u35: Option<f32>,

    pub num_polygons: i16,
}

impl FileConfig {
    pub fn new(num_polygons: &i16) -> Self {
        Self {
            u25: 0,
            u26: 1,
            u27: 0.0,
            u28: -1.0,
            u30: 0.0,
            u31_1: 0.0,
            u31_2: f32::from_bits(0x7AE14000),
            u31_3: f32::from_bits(0x00003F94),
            u31_4: f32::from_bits(0x9999A000),
            u32: 0x3FB9, // Based on hex B9 3F
            u33: [0x00, 0x01, 0x00],
            u34: -1.0,
            u29: 0,
            u35: None,
            num_polygons: *num_polygons,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use binrw::{BinRead, BinWrite};
    use std::io::Cursor;

    #[test]
    fn test_thm_header_full_integration() {
        // This tests ThmHeader::new -> FileInfo::new -> FileConfig::new
        let title = "Integrated Test Project";
        let author = "Tyler Henderson";
        let poly_count = 1234i16;

        let original = ThmHeader {
            file_setup: FileSetup::new(false),
            file_info: FileInfo::new(title, author, "Rust Lab", "Internal", "v2.0", "Standard"),
            file_config: FileConfig::new(&poly_count),
        };

        let mut buffer = Cursor::new(Vec::new());
        original
            .write_le(&mut buffer)
            .expect("Failed to serialize the full ThmHeader");
        let serialized_bytes = buffer.into_inner();

        // Check magic bytes (33 BB)
        assert_eq!(&serialized_bytes[0..2], b"\x33\xBB");

        let mut reader = Cursor::new(serialized_bytes);
        let decoded = ThmHeader::read_le(&mut reader).expect("Failed to deserialize the ThmHeader");

        // Check FileSetup (Defaults)
        assert_eq!(decoded.file_setup.horizontal_size, 5000);
        assert_eq!(decoded.file_setup.u29.to_bits(), 0x8000000A); // Special bit-pattern float

        // Check FileInfo (Strings)
        assert_eq!(decoded.file_info.title.text, title);
        assert_eq!(decoded.file_info.created_by.text, author);
        assert_eq!(decoded.file_info.version.text, "v2.0");

        // Check FileConfig (Argument-based data)
        assert_eq!(decoded.file_config.num_polygons, poly_count);
        // Verify u28 marker (-1.0) is present
        assert_eq!(decoded.file_config.u28, -1.0);
    }

    #[test]
    fn test_thm_header_round_trip() {
        let setup = FileSetup::new(false);
        let info = FileInfo::new(
            "Test Project",
            "Tyler Henderson",
            "Open Source",
            "User",
            "1.0.0",
            "Profile A",
        );
        let config = FileConfig::new(&42); // 42 polygons

        let original = ThmHeader {
            file_setup: setup,
            file_info: info,
            file_config: config,
        };

        let mut buffer = Cursor::new(Vec::new());
        original
            .write_le(&mut buffer)
            .expect("Failed to write ThmHeader");

        let bytes = buffer.into_inner();
        let mut reader = Cursor::new(bytes);
        let decoded = ThmHeader::read_le(&mut reader).expect("Failed to read ThmHeader back");

        assert_eq!(decoded.file_setup.horizontal_size, 5000);
        assert_eq!(decoded.file_info.title.text, "Test Project");
        assert_eq!(decoded.file_config.num_polygons, 42);

        // Verify the special float bit pattern was preserved (u29/u31)
        assert_eq!(decoded.file_setup.u29.to_bits(), 0x8000000A);
    }

    #[test]
    fn test_file_config_defaults_binary_accuracy() {
        // This test ensures that FileConfig::new() produces the exact
        // byte markers.
        let config = FileConfig::new(&959);

        let mut buffer = Cursor::new(Vec::new());
        config
            .write_le(&mut buffer)
            .expect("Failed to write FileConfig");
        let bytes = buffer.into_inner();

        assert_eq!(&bytes[8..12], &[0x00, 0x00, 0x80, 0xBF]);

        assert_eq!(&bytes[bytes.len() - 2..], &[0xBF, 0x03]);
    }

    #[test]
    fn test_magic_bytes_presence() {
        let header = ThmHeader {
            file_setup: FileSetup::new(false),
            file_info: FileInfo::new("", "", "", "", "", ""),
            file_config: FileConfig::new(&0),
        };

        let mut buffer = Cursor::new(Vec::new());
        header.write_le(&mut buffer).unwrap();
        let bytes = buffer.into_inner();

        // Verify the header starts with 33 BB
        assert_eq!(&bytes[0..2], b"\x33\xBB");
    }

    #[test]
    fn test_parse_header_from_hex() {
        let hex_data = hex_literal::hex!(
            "33 BB 88 13 00 00 88 13 00 00 00 00 7A 43 00 00 7A C3 FF FE FF 00 FF FF 00 00 00 00 7A 43 00 00 7A C3 CD CC CC 3D 00 00 80 3F 00 00 00 00 7A 43 00 00 7A C3 02 00 00 00 80 3F FF FF 01 00 00 00 06 00 00 00 20 41 01 00 05 00 00 00 00 00 0A 00 00 80 6A A2 60 69 00 00 00 00 0A 00 00 80 46 A5 60 69 00 00 00 00 FF FE FF 0D 65 00 78 00 61 00 6D 00 70 00 6C 00 65 00 20 00 74 00 69 00 74 00 6C 00 65 00 FF FE FF 10 63 00 72 00 65 00 61 00 74 00 65 00 64 00 20 00 62 00 79 00 20 00 74 00 79 00 6C 00 65 00 72 00 FF FE FF 1A 63 00 6F 00 6D 00 70 00 61 00 6E 00 79 00 20 00 69 00 73 00 20 00 74 00 79 00 6C 00 65 00 72 00 20 00 68 00 65 00 6E 00 64 00 65 00 72 00 73 00 6F 00 6E 00 FF FE FF 16 63 00 72 00 65 00 61 00 74 00 65 00 64 00 20 00 66 00 6F 00 72 00 20 00 6A 00 6F 00 68 00 6E 00 20 00 73 00 6D 00 69 00 74 00 68 00 FF FE FF 24 7C 00 56 00 65 00 72 00 73 00 69 00 6F 00 6E 00 20 00 37 00 2E 00 38 00 2E 00 37 00 31 00 2E 00 30 00 7C 00 56 00 65 00 72 00 73 00 69 00 6F 00 6E 00 20 00 37 00 2E 00 38 00 2E 00 37 00 31 00 2E 00 30 00 7C 00 7C 00 FF FE FF 04 53 00 69 00 6C 00 6C 00 00 00 01 00 00 00 00 00 00 00 80 BF 00 00 00 00 00 00 00 00 00 40 E1 7A 94 3F 00 00 00 A0 99 99 B9 3F 00 01 00 00 00 00 00 80 BF 00 00"
        );

        let mut reader = Cursor::new(hex_data);
        let header = ThmHeader::read_le(&mut reader).expect("Failed to parse header from hex");

        assert_eq!(header.file_info.title.text, "example title");
        assert_eq!(header.file_info.created_by.text, "created by tyler");
        assert!(header.file_info.version.text.contains("7.8.71.0"));
    }
}
