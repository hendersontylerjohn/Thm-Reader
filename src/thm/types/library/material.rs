use crate::thm::types::common::PascalWideString;
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct Material {
    #[brw(magic = b"\x10\xBB")]
    pub name: PascalWideString,
    pub conductivity: f32,
    pub absorptivity: f32,
    pub emissivity: f32,
    pub color: [u8; 4], // RGBA bytes
    pub type_flag: i16, // 0 = Solid, 1 = Cavity
    pub absorptivity_back: f32,
    pub emissivity_back: f32,

    #[bw(calc = if *type_flag == 1 { 1.0 } else { 0.0 })]
    pub cavity_flag: f32,

    #[bw(calc = if *conductivity == -1.0 { [0, 0] } else { [0, 0x0C] })]
    pub record_marker: [u8; 2],

    #[brw(pad_after = 65)] // Trailing padding
    _padding: (),

    // Logic for Cavity specific data
    #[br(if(type_flag == 1))]
    #[bw(if(*type_flag == 1))]
    pub cavity_data: Option<CavityData>,
}

impl Material {
    /// Helper to create a standard solid material (e.g., Redwood, Aluminum)
    pub fn new_solid(name: &str, conductivity: f32, emissivity: f32, color: [u8; 4]) -> Self {
        Self {
            name: PascalWideString::new(name),
            conductivity,
            absorptivity: 0.5,
            emissivity,
            color,
            type_flag: 0,
            absorptivity_back: 0.5,
            emissivity_back: 0.9,
            _padding: (),
            cavity_data: None,
        }
    }

    /// Helper to create a cavity material (e.g., Frame Cavity)
    pub fn new_cavity(name: &str, gas: &str, color: [u8; 4], cavity_model: CavityModel) -> Self {
        Self {
            name: PascalWideString::new(name),
            conductivity: 0.0,
            absorptivity: 0.5,
            emissivity: 0.9,
            color,
            type_flag: 1,
            absorptivity_back: 0.5,
            emissivity_back: 0.9,
            _padding: (),
            cavity_data: Some(CavityData {
                gas_name: PascalWideString::new(gas),
                cavity_type: cavity_model as i16,
                emissivity_front: 0.9,
                emissivity_back: 0.9,
            }),
        }
    }
}

pub enum CavityModel {
    CEN = 1,
    CENVentilated = 2,
    ISO15099 = 4,
    ISO15099Ventilated = 5,
}

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct CavityData {
    pub gas_name: PascalWideString,
    #[brw(pad_before = 2)]
    pub cavity_type: i16, // 4 = Frame Cavity
    pub emissivity_front: f32,
    pub emissivity_back: f32,
}

#[cfg(test)]
mod tests {
    use crate::thm::library::material::{CavityModel, Material};
    use crate::thm::library::read_list;
    use approx::assert_relative_eq;
    use binrw::{BinRead, BinWrite, Endian};
    use std::io::Cursor;

    #[test]
    fn test_material_library_round_trip() {
        // Create a Frame Cavity material manually
        let original = Material::new_cavity(
            "Frame Cavity NFRC",
            "Air",
            [0, 255, 0, 0],
            CavityModel::ISO15099,
        );

        let mut buffer = Cursor::new(Vec::new());
        original
            .write_le(&mut buffer)
            .expect("Failed to write Material");
        let bytes = buffer.into_inner();

        // Check magic marker 0x10BB
        assert_eq!(bytes[0], 0x10);
        assert_eq!(bytes[1], 0xBB);

        let mut reader = Cursor::new(bytes);
        let decoded = Material::read_le(&mut reader).expect("Failed to read back Material");

        assert_eq!(decoded.name.text, "Frame Cavity NFRC");
        assert_eq!(decoded.type_flag, 1);

        let cavity = decoded.cavity_data.as_ref().unwrap();
        assert_eq!(cavity.gas_name.text, "Air");
        assert_eq!(cavity.cavity_type, 4);
    }

    #[test]
    fn test_solid_material_no_cavity_data() {
        let original = Material::new_solid("Aluminum", 237.0, 0.9, [64, 64, 255, 0]);

        let mut buffer = Cursor::new(Vec::new());
        original.write_le(&mut buffer).unwrap();

        let bytes = buffer.into_inner();
        let mut reader = Cursor::new(bytes);
        let decoded = Material::read_le(&mut reader).unwrap();

        assert_eq!(decoded.type_flag, 0);
        assert!(decoded.cavity_data.is_none());
        assert_relative_eq!(decoded.conductivity, 237.0);
    }

    #[test]
    fn test_material_cavity_library() {
        let hex_data = hex_literal::hex!(
            "10 BB FF FE FF 38 52 00 65 00 64 00 77 00 6F 00 6F 00 64 00 2C 00 20 00 43 00 65 00 64 00 61 00 72 00 2C 00 20 00 48 00 65 00 6D 00 6C 00 6F 00 63 00 6B 00 2C 00 20 00 44 00 6F 00 75 00 67 00 6C 00 61 00 73 00 20 00 46 00 69 00 72 00 2C 00 20 00 57 00 68 00 69 00 74 00 65 00 20 00 46 00 69 00 72 00 2C 00 20 00 43 00 79 00 70 00 72 00 65 00 73 00 73 00 AE 47 E1 3D 00 00 00 3F 66 66 66 3F CE 67 00 00 00 00 00 00 00 3F 66 66 66 3F 00 00 00 00 00 0C 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 10 BB FF FE FF 15 46 00 72 00 61 00 6D 00 65 00 20 00 43 00 61 00 76 00 69 00 74 00 79 00 20 00 4E 00 46 00 52 00 43 00 20 00 31 00 30 00 30 00 00 00 00 00 00 00 00 3F 66 66 66 3F 00 FF 00 00 01 00 00 00 00 3F 66 66 66 3F 00 00 80 3F 00 0C 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 FF FE FF 03 41 00 69 00 72 00 00 00 04 00 66 66 66 3F 66 66 66 3F 10 BB FF FE FF 27 45 00 74 00 68 00 79 00 6C 00 65 00 6E 00 65 00 20 00 50 00 72 00 6F 00 70 00 79 00 6C 00 65 00 6E 00 65 00 20 00 44 00 69 00 65 00 6E 00 65 00 20 00 4D 00 6F 00 6E 00 6F 00 6D 00 65 00 72 00 20 00 28 00 45 00 50 00 44 00 4D 00 29 00 00 00 80 3E 00 00 00 3F 66 66 66 3F C5 FE 01 00 00 00 00 00 00 3F 66 66 66 3F 00 00 00 00 00 0C 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 10 BB FF FE FF 00 00 00 80 BF 00 00 00 3F 66 66 66 3F 00 00 00 00 00 00 00 00 00 3F 66 66 66 3F 00 00 00 00 00 0C"
        );

        let mut reader = Cursor::new(hex_data);
        let materials: Vec<Material> =
            read_list(&mut reader, Endian::Little, ([0x10, 0xBB],)).unwrap();

        assert!(!materials.is_empty(), "Material library is empty");
        println!("Parsed {} materials.", materials.len());
        for m in &materials {
            println!("Material: {:?}", m);
        }

        // Assertions
        assert_eq!(materials.len(), 4);

        let m0 = &materials[0];
        assert!(m0.name.text.starts_with("Redwood"));
        assert_relative_eq!(m0.conductivity, 0.11, epsilon = 0.0001);
        assert_relative_eq!(m0.absorptivity, 0.5, epsilon = 0.0001);
        assert_relative_eq!(m0.emissivity, 0.9, epsilon = 0.0001);
        assert_eq!(m0.color, [206, 103, 0, 0]);
        assert_eq!(m0.type_flag, 0);
        assert!(m0.cavity_data.is_none());

        let m1 = &materials[1];
        assert!(m1.name.text.contains("Frame Cavity"));
        assert_relative_eq!(m1.conductivity, 0.0, epsilon = 0.001);
        assert_relative_eq!(m1.emissivity, 0.9, epsilon = 0.0001);
        assert_eq!(m1.color, [0, 255, 0, 0]);
        assert_eq!(m1.type_flag, 1);
        let cavity = m1.cavity_data.as_ref().expect("Cavity data missing");
        assert!(cavity.gas_name.text.contains("Air"));

        let m3 = &materials[3];
        assert_eq!(m3.name.text, "");
        assert_relative_eq!(m3.conductivity, -1.0, epsilon = 0.0001);
        assert_eq!(m3.color, [0, 0, 0, 0]);
    }

    #[test]
    fn test_material_library() {
        let hex_data = hex_literal::hex!(
            "10 BB FF FE FF 08 53 00 69 00 6C 00 69 00 63 00 6F 00 6E 00 65 00 33 33 B3 3E 00 00 00 3F 66 66 66 3F 97 00 97 00 00 00 00 00 00 3F 66 66 66 3F 00 00 00 00 00 0C 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 10 BB FF FE FF 0B 56 00 65 00 72 00 6D 00 69 00 63 00 75 00 6C 00 69 00 74 00 65 00 2D B2 9D 3D 00 00 00 3F 66 66 66 3F B8 70 70 00 00 00 00 00 00 3F 66 66 66 3F 00 00 00 00 00 0C 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 10 BB FF FE FF 04 46 00 65 00 6C 00 74 00 CD CC 4C 3D 00 00 00 3F 66 66 66 3F DF DF 00 00 00 00 00 00 00 3F 66 66 66 3F 00 00 00 00 00 0C 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 10 BB FF FE FF 00 00 00 80 BF 00 00 00 3F 66 66 66 3F 00 00 00 00 00 00 00 00 00 3F 66 66 66 3F 00 00 00 00 00 00"
        );

        let mut reader = Cursor::new(hex_data);
        let materials: Vec<Material> =
            read_list(&mut reader, Endian::Little, ([0x10, 0xBB],)).unwrap();

        assert!(!materials.is_empty(), "Material library is empty");
        println!("Parsed {} materials.", materials.len());
        for m in &materials {
            println!("Material: {:?}", m);
        }

        // Assertions
        assert_eq!(materials.len(), 4);

        let m0 = &materials[0];
        assert!(m0.name.text.starts_with("Silicone"));
        assert_relative_eq!(m0.conductivity, 0.35, epsilon = 0.0001);
        assert_relative_eq!(m0.absorptivity, 0.5, epsilon = 0.0001);
        assert_relative_eq!(m0.emissivity, 0.9, epsilon = 0.0001);
        assert_eq!(m0.color, [151, 0, 151, 0]);
        assert_eq!(m0.type_flag, 0);
        assert!(m0.cavity_data.is_none());

        let m1 = &materials[1];
        assert!(m1.name.text.contains("Vermiculite"));
        assert_relative_eq!(m1.conductivity, 0.077, epsilon = 0.001);
        assert_relative_eq!(m1.emissivity, 0.9, epsilon = 0.0001);
        assert_eq!(m1.color, [184, 112, 112, 0]);

        let m3 = &materials[3];
        assert_eq!(m3.name.text, "");
        assert_relative_eq!(m3.conductivity, -1.0, epsilon = 0.0001);
        assert_eq!(m3.color, [0, 0, 0, 0]);
    }
}
