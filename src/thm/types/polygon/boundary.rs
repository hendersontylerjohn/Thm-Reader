use crate::thm::types::common::{PascalWideString, Vertex};
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct BoundaryPolygon {
    pub boundary_name: PascalWideString,
    pub tag: PascalWideString,
    pub blocking_surface: [u8; 2],
    #[brw(pad_before = 2)]
    pub boundary_type: [u8; 2],

    #[br(args(boundary_type))]
    #[bw(args(*boundary_type))]
    pub boundary: Boundary,

    #[br(ignore)]
    pub next_flag: Vec<u8>,
}

impl BoundaryPolygon {
    pub fn new_standard(
        name: &str,
        tag: &str,
        blocking_surface: [u8; 2],
        id: i16,
        vertices: Vec<Vertex>,
        material: &str,
        next_flag: Vec<u8>,
        emissivity: f32,
        boundary_type: [u8; 2],
    ) -> Self {
        Self {
            boundary_name: PascalWideString::new(name),
            tag: PascalWideString::new(tag),
            blocking_surface,
            // Typically 0x01, 0x00 but in the case of the adiabatic boundary on the top of IGU should be 0x09, 0x00
            boundary_type,
            boundary: Boundary::Standard(StandardBoundary::new(id, vertices, material, emissivity)),
            next_flag,
        }
    }

    pub fn new_frame_cavity(
        name: &str,
        tag: &str,
        blocking_surface: [u8; 2],
        id: i16,
        vertices: Vec<Vertex>,
        material: &str,
        next_flag: Vec<u8>,
        emissivity: f32,
    ) -> Self {
        Self {
            boundary_name: PascalWideString::new(name),
            tag: PascalWideString::new(tag),
            blocking_surface,
            boundary_type: [0x40, 0x00],
            boundary: Boundary::FrameCavity(FrameCavityBoundary::new(
                id, vertices, material, emissivity,
            )),
            next_flag,
        }
    }

    pub fn new_glazing(
        name: &str,
        tag: &str,
        blocking_surface: [u8; 2],
        id: i16,
        vertices: Vec<Vertex>,
        material: &str,
        temp: f32,
        next_flag: Vec<u8>,
        side: u16,
        emissivity: f32,
    ) -> Self {
        Self {
            boundary_name: PascalWideString::new(name),
            tag: PascalWideString::new(tag),
            blocking_surface,
            boundary_type: [0x07, 0x00],
            boundary: Boundary::Glazing(GlazingBoundary::new(
                id, vertices, material, temp, side, emissivity,
            )),
            next_flag,
        }
    }
}

#[binrw]
#[derive(Debug, Serialize)]
#[brw(import(boundary_type: [u8; 2]))]
pub enum Boundary {
    #[br(pre_assert(boundary_type == [0x40, 0x00] || boundary_type == [0x41, 0x00]))]
    FrameCavity(FrameCavityBoundary),

    #[br(pre_assert(
        boundary_type == [0x05, 0x00] || boundary_type == [0x07, 0x00]
    ))]
    Glazing(GlazingBoundary),

    Standard(StandardBoundary),
}

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct FrameCavityBoundary {
    pub polygon_reference: [u8; 4],
    pub vertex_count: u16,
    #[br(count = vertex_count)]
    pub vertices: Vec<Vertex>,
    pub enclosure_id: u16,
    #[brw(pad_before = 10)]
    pub emissivity: f32,
    #[brw(pad_before = 4)]
    pub polygon_id: i16,
    #[brw(pad_before = 12)]
    pub material_ref: PascalWideString,
}

impl FrameCavityBoundary {
    pub fn new(id: i16, vertices: Vec<Vertex>, material: &str, emissivity: f32) -> Self {
        let count = vertices.len() as u16;
        Self {
            polygon_reference: [0; 4],
            vertex_count: count,
            enclosure_id: 1,
            vertices,
            emissivity,
            polygon_id: id,
            material_ref: PascalWideString::new(material),
        }
    }
}

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct StandardBoundary {
    pub polygon_reference: [u8; 4],
    pub vertex_count: u16,
    #[br(count = vertex_count)]
    pub vertices: Vec<Vertex>,
    #[brw(pad_before = 12)]
    pub emissivity: f32,
    #[brw(pad_before = 4)]
    pub polygon_id: i16,
    #[brw(pad_before = 12)]
    pub material_ref: PascalWideString,
}

impl StandardBoundary {
    pub fn new(id: i16, vertices: Vec<Vertex>, material: &str, emissivity: f32) -> Self {
        let count = vertices.len() as u16;
        Self {
            polygon_reference: [0; 4],
            vertex_count: count,
            vertices,
            emissivity,
            polygon_id: id,
            material_ref: PascalWideString::new(material),
        }
    }
}

#[binrw]
#[derive(Debug, Serialize)]
pub struct GlazingBoundary {
    pub polygon_reference: [u8; 4],
    pub vertex_count: u16,
    #[br(count = vertex_count)]
    pub vertices: Vec<Vertex>,
    #[bw(calc = 1)]
    pub enclosure_id: u16,
    #[brw(pad_before = 8)]
    // 00 Adiabatic
    // 01 Exterior
    // 02 Interior
    // 03 Open
    pub side: u16,
    pub emissivity: f32,
    pub temperature: f32,
    pub polygon_id: i16,
    #[brw(pad_before = 12)]
    pub material_ref: PascalWideString,
}

impl GlazingBoundary {
    pub fn new(
        id: i16,
        vertices: Vec<Vertex>,
        material: &str,
        temp: f32,
        side: u16,
        emissivity: f32,
    ) -> Self {
        let count = vertices.len() as u16;
        Self {
            polygon_reference: [0; 4],
            vertex_count: count,
            vertices,
            side,
            emissivity,
            temperature: temp,
            polygon_id: id,
            material_ref: PascalWideString::new(material),
        }
    }
}

#[cfg(test)]
mod boundary_tests {
    use super::*;
    use binrw::{BinRead, BinWrite};
    use std::io::Cursor;

    #[test]
    fn test_boundary_polygon_full_round_trip() {
        let vertices = vec![Vertex { x: 0.0, y: 0.0 }, Vertex { x: 5.0, y: 0.0 }];

        let original = BoundaryPolygon::new_standard(
            "Exterior",
            "Tag1",
            [0x00, 0x00],
            99,
            vertices,
            "Adiabatic",
            vec![0x07, 0x80],
            0.9,
            [0x01, 0x00],
        );

        let mut buffer = Cursor::new(Vec::new());
        original.write_le(&mut buffer).unwrap();

        let bytes = buffer.into_inner();
        let mut reader = Cursor::new(bytes);
        let decoded = BoundaryPolygon::read_le(&mut reader).unwrap();

        assert_eq!(decoded.boundary_name.text, "Exterior");
        assert_eq!(decoded.boundary_type, [0x01, 0x00]);

        if let Boundary::Standard(s) = decoded.boundary {
            assert_eq!(s.vertex_count, 2);
            assert_eq!(s.material_ref.text, "Adiabatic");
            assert_eq!(s.polygon_id, 99);
        } else {
            panic!("Expected Standard boundary variant");
        }
    }
}
