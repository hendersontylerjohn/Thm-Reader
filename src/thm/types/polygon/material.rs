use crate::thm::types::common::{PascalWideString, Vertex};
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct MaterialPolygon {
    pub material_name: PascalWideString,

    pub vertex_flags: [u8; 4],

    pub vertex_count: u16,

    #[br(count = vertex_count)]
    pub vertices: Vec<Vertex>,

    #[brw(pad_before = 16)]
    pub cavity_flag: [u8; 2],

    pub polygon_reference: [u8; 4],

    #[br(args([cavity_flag[0], cavity_flag[1]]))]
    #[bw(args([cavity_flag[0], cavity_flag[1]]))]
    pub footer: PolygonFooter,

    pub terminator: [u8; 6],

    #[br(ignore)]
    pub next_flag: Vec<u8>,
}

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub enum PolygonKind {
    Regular,
    Cavity(CavityData),
}

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct CavityData {
    pub emissivity1: f32,
    pub emissivity2: f32,
    pub side1_temp: f32,
    pub side2_temp: f32,
    pub cavity_height: f32,
    pub pressure: f32,
    pub emissivity_flag: i16,
}

impl MaterialPolygon {
    pub fn new(
        name: &str,
        vertex_flags: [u8; 4],
        vertices: Vec<Vertex>,
        kind: PolygonKind, // Replaces is_cavity
        id: i16,
        next_flag: Vec<u8>,
        terminator: [u8; 6],
    ) -> Self {
        let (flag, footer) = match kind {
            PolygonKind::Cavity(data) => (
                [0x10, 0x00],
                PolygonFooter::Cavity(PolygonFooterCavity::new(
                    id,
                    data.emissivity1,
                    data.emissivity2,
                    data.side1_temp,
                    data.side2_temp,
                    data.cavity_height,
                    data.pressure,
                    data.emissivity_flag,
                )),
            ),
            PolygonKind::Regular => (
                [0x00, 0x00],
                PolygonFooter::Regular(PolygonFooterRegular { polygon_id: id }),
            ),
        };

        let vertex_count = vertices.len();

        Self {
            material_name: PascalWideString::new(name),
            vertex_flags,
            vertices,
            vertex_count: vertex_count as u16,
            cavity_flag: flag,
            polygon_reference: [0; 4],
            footer,
            terminator,
            next_flag,
        }
    }
}

#[binrw]
#[derive(Debug, Serialize)]
#[brw(import(flag: [u8; 2]))]
pub enum PolygonFooter {
    #[br(pre_assert(flag == [0x10, 0x00]))]
    Cavity(PolygonFooterCavity),

    Regular(PolygonFooterRegular),
}

#[binrw]
#[derive(Debug, Serialize)]
pub struct PolygonFooterCavity {
    #[br(count = 6)]
    #[bw(calc = vec![0x00, 0x00, 0x04, 0xBB, 0x00, 0x00])]
    _separator: Vec<u8>,

    pub emissivity1: f32,
    pub emissivity2: f32,
    pub side1_temp: f32,
    pub side2_temp: f32,
    pub horizontal_dim: f32,
    pub vertical_dim: f32,
    #[brw(pad_before = 2)]
    pub cavity_height: f32,
    #[brw(pad_before = 4)]
    pub emissivity_flag: i16,
    pub pressure: f32,
    pub polygon_id: i16,
}

impl PolygonFooterCavity {
    /// Creates a Cavity footer with standard physical defaults.
    pub fn new(
        id: i16,
        emissivity1: f32,
        emissivity2: f32,
        side1_temp: f32,
        side2_temp: f32,
        cavity_height: f32,
        pressure: f32,
        emissivity_flag: i16,
    ) -> Self {
        Self {
            emissivity1,
            emissivity2,
            side1_temp,
            side2_temp,
            horizontal_dim: 1.0,
            vertical_dim: 1.0,
            cavity_height,
            pressure,
            polygon_id: id,
            emissivity_flag,
        }
    }
}

#[binrw]
#[derive(Debug, Serialize)]
pub struct PolygonFooterRegular {
    #[brw(pad_before = 2)]
    pub polygon_id: i16,
}

#[cfg(test)]
mod tests {
    use super::super::Polygon;
    use super::*;
    use approx::assert_relative_eq;
    use binrw::{BinRead, BinWrite};
    use std::io::Cursor;

    #[test]
    fn test_parse_material_polygon() {
        let hex_data = hex_literal::hex!(
            "0E BB FF FE FF 38 52 00 65 00 64 00 77 00 6F 00 6F 00 64 00 2C 00 20 00 43 00 65 00 64 00 61 00 72 00 2C 00 20 00 48 00 65 00 6D 00 6C 00 6F 00 63 00 6B 00 2C 00 20 00 44 00 6F 00 75 00 67 00 6C 00 61 00 73 00 20 00 46 00 69 00 72 00 2C 00 20 00 57 00 68 00 69 00 74 00 65 00 20 00 46 00 69 00 72 00 2C 00 20 00 43 00 79 00 70 00 72 00 65 00 73 00 73 00 01 00 01 00 03 00 67 E6 59 43 00 80 7E C3 CD CC 79 43 67 26 81 C3 9A 99 76 43 67 66 70 C3 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 78 29 26 02 00 00 01 00 FF FF FF FF 00 00"
        );

        let mut reader = Cursor::new(hex_data);
        let polygon = Polygon::read_le(&mut reader).expect("Failed to read polygon from hex");

        if let Polygon::Material(m) = polygon {
            // Print parsed material info for debugging (vertices, name, etc.)
            println!("Material: {:?}", m);
            println!("Material name: {}", m.material_name.text);
            println!("Vertex count: {}", m.vertex_count);
            for (i, v) in m.vertices.iter().enumerate() {
                println!("Vertex {}: x = {}, y = {}", i, v.x, v.y);
            }

            assert!(m.material_name.text.contains("Redwood"));
            assert_eq!(m.vertex_count, 3);
            assert_eq!(m.vertices.len(), 3);

            assert_relative_eq!(m.vertices[0].x, 217.90001, epsilon = 0.0001);
            assert_relative_eq!(m.vertices[0].y, -254.5, epsilon = 0.0001);
        } else {
            panic!("Parsed as wrong variant!");
        }
    }

    #[test]
    fn test_cavity_polygon_round_trip() {
        let vertices = vec![
            Vertex { x: 0.0, y: 0.0 },
            Vertex { x: 10.0, y: 0.0 },
            Vertex { x: 10.0, y: 10.0 },
            Vertex { x: 0.0, y: 10.0 },
        ];

        let kind = PolygonKind::Cavity(CavityData {
            emissivity1: 0.9,
            emissivity2: 0.9,
            side1_temp: 20.0,
            side2_temp: 20.0,
            cavity_height: 10.0,
            pressure: 101325.0,
            emissivity_flag: 0,
        });

        let original = MaterialPolygon::new(
            "Air Gap",
            [0x01, 0x00, 0x01, 0x00],
            vertices,
            kind,
            505,
            vec![0x10, 0x80],
            [0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00],
        );

        let mut buffer = Cursor::new(Vec::new());
        original
            .write_le(&mut buffer)
            .expect("Failed to write cavity polygon");
        let bytes = buffer.into_inner();

        let mut reader = Cursor::new(bytes);
        let decoded = MaterialPolygon::read_le(&mut reader).expect("Failed to read back");

        assert_eq!(decoded.material_name.text, "Air Gap");
        assert_eq!(decoded.vertex_count, 4);
        assert_eq!(decoded.cavity_flag, [0x10, 0x00]);

        println!("Decoded: {:?}", decoded);

        if let PolygonFooter::Cavity(cavity) = decoded.footer {
            assert_eq!(cavity.polygon_id, 505);
            assert_eq!(cavity.emissivity1, 0.9); // Default from new()
        } else {
            panic!("Expected Cavity footer, found Regular");
        }
    }
}
