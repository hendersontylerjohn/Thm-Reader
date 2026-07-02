use super::common::PascalWideString;
use binrw::binrw;
use serde::Serialize;

pub mod boundary;
pub mod material;
use self::boundary::BoundaryPolygon;
use self::material::MaterialPolygon;
use crate::thm::types::common::Vertex;
use crate::thm::types::polygon::material::PolygonKind;

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub enum Polygon {
    // Material polygon
    #[brw(little, magic = b"\x0E\xBB")]
    Material(MaterialPolygon),

    // Boundary polygon
    #[brw(little, magic = b"\x09\xBB")]
    Boundary(BoundaryPolygon),

    // Unknown polygon type
    #[br(little)]
    Other(PascalWideString),
}

impl Polygon {
    pub fn new_material(
        name: &str,
        vertex_flags: [u8; 4],
        vertices: Vec<Vertex>,
        kind: PolygonKind,
        id: i16,
        next_flag: Vec<u8>,
        terminator: [u8; 6],
    ) -> Self {
        Self::Material(MaterialPolygon::new(
            name,
            vertex_flags,
            vertices,
            kind,
            id,
            next_flag,
            terminator,
        ))
    }

    /// Creates a new Standard Boundary Polygon.
    pub fn new_standard_boundary(
        name: &str,
        tag: &str,
        is_blocking: bool,
        id: i16,
        vertices: Vec<Vertex>,
        material: &str,
        next_flag: Vec<u8>,
        emissivity: f32,
        boundary_type: [u8; 2],
    ) -> Self {
        let blocking_surface = match is_blocking {
            true => [0x01, 0x00],
            false => [0x00, 0x00],
        };
        Self::Boundary(BoundaryPolygon::new_standard(
            name,
            tag,
            blocking_surface,
            id,
            vertices,
            material,
            next_flag,
            emissivity,
            boundary_type,
        ))
    }

    /// Creates a new Frame Cavity Boundary Polygon.
    pub fn new_frame_boundary(
        name: &str,
        tag: &str,
        is_blocking: bool,
        id: i16,
        vertices: Vec<Vertex>,
        material: &str,
        next_flag: Vec<u8>,
        emissivity: f32,
    ) -> Self {
        let blocking_surface = match is_blocking {
            true => [0x01, 0x00],
            false => [0x00, 0x00],
        };

        Self::Boundary(BoundaryPolygon::new_frame_cavity(
            name,
            tag,
            blocking_surface,
            id,
            vertices,
            material,
            next_flag,
            emissivity,
        ))
    }

    /// Creates a new Glazing Boundary Polygon.
    pub fn new_glazing_boundary(
        name: &str,
        tag: &str,
        is_blocking: bool,
        id: i16,
        vertices: Vec<Vertex>,
        material: &str,
        temp: f32,
        next_flag: Vec<u8>,
        side: u16,
        emissivity: f32,
    ) -> Self {
        let blocking_surface = match is_blocking {
            true => [0x01, 0x00],
            false => [0x00, 0x00],
        };
        Self::Boundary(BoundaryPolygon::new_glazing(
            name,
            tag,
            blocking_surface,
            id,
            vertices,
            material,
            temp,
            next_flag,
            side,
            emissivity,
        ))
    }

    pub fn is_material(&self) -> bool {
        matches!(self, Self::Material(_))
    }

    pub fn is_boundary(&self) -> bool {
        matches!(self, Self::Boundary(_))
    }

    pub fn get_id(&self) -> Option<i16> {
        match self {
            Polygon::Material(m) => match &m.footer {
                material::PolygonFooter::Cavity(c) => Some(c.polygon_id),
                material::PolygonFooter::Regular(r) => Some(r.polygon_id),
            },
            Polygon::Boundary(b) => match &b.boundary {
                boundary::Boundary::FrameCavity(f) => Some(f.polygon_id),
                boundary::Boundary::Standard(s) => Some(s.polygon_id),
                boundary::Boundary::Glazing(g) => Some(g.polygon_id),
            },
            Polygon::Other(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use binrw::{BinRead, BinWrite};
    use std::io::Cursor;

    #[test]
    fn test_polygon_material_round_trip() {
        let vertices = vec![
            Vertex { x: 0.0, y: 0.0 },
            Vertex { x: 10.0, y: 0.0 },
            Vertex { x: 5.0, y: 5.0 },
        ];
        let kind = PolygonKind::Regular;

        let original = Polygon::new_material(
            "Mineral Wool",
            [0x01, 0x00, 0x01, 0x00],
            vertices,
            kind,
            42,
            vec![0x10, 0x80],
            [0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00],
        );

        let mut buffer = Cursor::new(Vec::new());
        original
            .write_le(&mut buffer)
            .expect("Failed to write Material Polygon");

        let bytes = buffer.into_inner();
        // Check magic bytes manually: 0x0E 0xBB
        assert_eq!(bytes[0], 0x0E);
        assert_eq!(bytes[1], 0xBB);

        let mut reader = Cursor::new(bytes);
        let decoded = Polygon::read_le(&mut reader).expect("Failed to read Polygon back");

        assert!(decoded.is_material());
        assert_eq!(decoded.get_id(), Some(42));
    }

    #[test]
    fn test_polygon_boundary_round_trip() {
        let vertices = vec![Vertex { x: 0.0, y: 0.0 }, Vertex { x: 1.0, y: 0.0 }];

        let original = Polygon::new_standard_boundary(
            "Exterior",
            "SHGC",
            false,
            101,
            vertices,
            "Air",
            vec![0x07, 0x80],
            0.9,
            [0x01, 0x00],
        );

        let mut buffer = Cursor::new(Vec::new());
        original
            .write_le(&mut buffer)
            .expect("Failed to write Boundary Polygon");

        let bytes = buffer.into_inner();
        // Check magic bytes manually: 0x09 0xBB
        assert_eq!(bytes[0], 0x09);
        assert_eq!(bytes[1], 0xBB);

        let mut reader = Cursor::new(bytes);
        let decoded = Polygon::read_le(&mut reader).expect("Failed to read Polygon back");

        assert!(decoded.is_boundary());
        assert_eq!(decoded.get_id(), Some(101));
    }

    #[test]
    fn test_glazing_boundary_dispatch() {
        let original = Polygon::new_glazing_boundary(
            "Window",
            "Radiation",
            false,
            500,
            vec![],
            "Argon",
            15.5,
            vec![0x07, 0x80],
            0,
            0.9,
        );

        let mut buffer = Cursor::new(Vec::new());
        original.write_le(&mut buffer).unwrap();

        let mut reader = Cursor::new(buffer.into_inner());
        let decoded = Polygon::read_le(&mut reader).unwrap();

        if let Polygon::Boundary(BoundaryPolygon {
            boundary: boundary::Boundary::Glazing(g),
            ..
        }) = decoded
        {
            assert_eq!(g.temperature, 15.5);
            assert_eq!(g.polygon_id, 500);
        } else {
            panic!("Failed to dispatch to Glazing variant");
        }
    }
}
