use crate::thm::types::common::PascalWideString;
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Serialize)]
#[br(little)]
pub struct BoundaryCondition {
    #[brw(magic = b"\x07\xBB")]
    pub name: PascalWideString,

    // 0 = Adiabatic, 6 = Glazing Cavity, 7 = Frame Cavity
    pub type_id: i16,

    pub h: f32, // Convection coefficient
    pub heatflux: f32,
    pub temp: f32,
    pub color: [u8; 4], // RGBA bytes

    pub tf: f32,
    pub hr: f32,
    pub ei: f32,
    pub view_factor: f32,
    pub unknown1: f32,

    pub constant_temp_flag: i16,
    pub radiation_model: i16,
    pub radiation_flag: i16,
    pub flux_flag: i16,
    pub convection_flag: i16,

    pub flag: i16,
    pub flag2: i16,
    pub flag3: i16,

    pub emissivity_modifier: f32,
    pub relative_humidity: f32,
}

impl BoundaryCondition {
    /// Creates a new Boundary Condition with standard physical defaults.
    pub fn new(
        name: &str,
        type_id: i16,
        h: f32,
        heatflux: f32,
        temp: f32,
        color: [u8; 4],
        tf: f32,
        hr: f32,
        ei: f32,
        view_factor: f32,
        unknown1: f32,
        constant_temp_flag: i16,
        radiation_model: i16,
        radiation_flag: i16,
        flux_flag: i16,
        convection_flag: i16,
        flag: i16,
        flag2: i16,
        flag3: i16,
        emissivity_modifier: f32,
        relative_humidity: f32,
    ) -> Self {
        Self {
            name: PascalWideString::new(name),
            type_id,
            h,
            heatflux,
            temp,
            color,
            tf,
            hr,
            ei,
            view_factor,
            unknown1,
            constant_temp_flag,
            radiation_model,
            radiation_flag,
            flux_flag,
            convection_flag,
            flag,
            flag2, // Common library marker
            flag3,
            emissivity_modifier,
            relative_humidity,
        }
    }
    pub fn new_default() -> Self {
        Self {
            name: PascalWideString::new(""),
            type_id: 0,
            h: -1.0,
            heatflux: 0.0,
            temp: 0.0,
            color: [0, 0, 0, 0],
            tf: 0.0,
            hr: 0.0,
            ei: 1.0,
            view_factor: 1.0,
            unknown1: 0.0,
            constant_temp_flag: 1,
            radiation_model: 0,
            radiation_flag: 1,
            flux_flag: 0,
            convection_flag: 1,
            flag: 0,
            flag2: 0,
            flag3: 0,
            emissivity_modifier: 1.0,
            relative_humidity: 50.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::thm::library::bc::BoundaryCondition;
    use crate::thm::library::read_list;
    use approx::assert_relative_eq;
    use binrw::{BinRead, BinWrite, Endian};
    use std::io::Cursor;

    #[test]
    fn test_bc_library_round_trip() {
        let hex_data = hex_literal::hex!(
            "07 BB FF FE FF 16 47 00 6C 00 61 00 7A 00 69 00 6E 00 67 00 20 00 43 00 61 00 76 00 69 00 74 00 79 00 20 00 53 00 75 00 72 00 66 00 61 00 63 00 65 00 06 00 00 00 00 00 00 00 00 00 00 00 00 00 FF 00 00 00 00 00 00 00 00 00 00 00 00 00 80 3F 00 00 80 3F 00 00 00 00 00 00 00 00 00 00 00 00 00 00 0C 00 00 00 00 00 00 00 80 3F 00 00 48 42"
        );

        let mut reader = Cursor::new(hex_data);
        let bc = BoundaryCondition::read_le(&mut reader).expect("Failed to read BC");
        assert_eq!(bc.type_id, 6);
        assert!(bc.name.text.contains("Glazing Cavity"));

        let mut write_buf = Cursor::new(Vec::new());
        bc.write_le(&mut write_buf).expect("Failed to write BC");
        let bytes = write_buf.into_inner();

        assert_eq!(bytes[0], 0x07);
        assert_eq!(bytes[1], 0xBB);

        let mut reader2 = Cursor::new(bytes);
        let bc_final = BoundaryCondition::read_le(&mut reader2).expect("Failed to re-read BC");

        assert_eq!(bc.name.text, bc_final.name.text);
        assert_eq!(bc.type_id, bc_final.type_id);
        assert_relative_eq!(bc.h, bc_final.h);
        assert_relative_eq!(bc.relative_humidity, bc_final.relative_humidity);
    }

    #[test]
    fn test_create_new_bc() {
        let original = BoundaryCondition::new_default();

        let mut buffer = Cursor::new(Vec::new());
        original.write_le(&mut buffer).unwrap();

        let mut reader = Cursor::new(buffer.into_inner());
        let decoded = BoundaryCondition::read_le(&mut reader).unwrap();

        assert_eq!(decoded.name.text, "");
        assert_eq!(decoded.type_id, 0);
        assert_relative_eq!(decoded.h, -1.0);
        assert_relative_eq!(decoded.temp, 0.0);
        assert_eq!(decoded.convection_flag, 1);
    }

    #[test]
    fn test_bc_library() {
        let hex_data = hex_literal::hex!(
            "07 BB FF FE FF 16 47 00 6C 00 61 00 7A 00 69 00 6E 00 67 00 20 00 43 00 61 00 76 00 69 00 74 00 79 00 20 00 53 00 75 00 72 00 66 00 61 00 63 00 65 00 06 00 00 00 00 00 00 00 00 00 00 00 00 00 FF 00 00 00 00 00 00 00 00 00 00 00 00 00 80 3F 00 00 80 3F 00 00 00 00 00 00 00 00 00 00 00 00 00 00 0C 00 00 00 00 00 00 00 80 3F 00 00 48 42 07 BB FF FE FF 09 41 00 64 00 69 00 61 00 62 00 61 00 74 00 69 00 63 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 80 3F 00 00 80 3F 00 00 00 00 00 00 00 00 00 00 01 00 00 00 0C 00 00 00 00 00 00 00 80 3F 00 00 48 42 07 BB FF FE FF 16 4E 00 46 00 52 00 43 00 20 00 31 00 30 00 30 00 2D 00 32 00 30 00 31 00 30 00 20 00 45 00 78 00 74 00 65 00 72 00 69 00 6F 00 72 00 01 00 00 00 D0 41 00 00 00 00 00 00 90 C1 00 80 C0 00 00 00 90 C1 CD CD CD CD 00 00 80 3F 00 00 80 3F 00 00 00 00 00 00 01 00 01 00 00 00 01 00 0C 00 00 00 00 00 00 00 80 3F 00 00 48 42 07 BB FF FE FF 33 44 00 6F 00 75 00 62 00 6C 00 65 00 20 00 43 00 6C 00 65 00 61 00 72 00 20 00 77 00 69 00 74 00 68 00 20 00 41 00 72 00 67 00 6F 00 6E 00 20 00 28 00 49 00 44 00 3A 00 34 00 29 00 20 00 55 00 2D 00 66 00 61 00 63 00 74 00 6F 00 72 00 20 00 49 00 6E 00 73 00 69 00 64 00 65 00 20 00 46 00 69 00 6C 00 6D 00 01 00 87 32 33 40 00 00 00 00 00 00 A8 41 FF 00 00 00 00 00 A8 41 9A A0 90 40 00 00 80 3F 00 00 80 3F 00 00 00 00 00 00 03 00 01 00 00 00 01 00 06 00 00 00 01 00 00 00 80 3F 00 00 48 42 07 BB FF FE FF 00 00 00 00 00 80 BF 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 80 3F 00 00 80 3F 00 00 00 00 00 00 00 00 01 00 00 00 00 00 00 00 00 00 00 00 00 00 80 3F 00 00 48 42"
        );

        let mut reader = Cursor::new(hex_data);
        let bc_library: Vec<BoundaryCondition> =
            read_list(&mut reader, Endian::Little, ([0x07, 0xBB],)).unwrap();

        assert!(
            !bc_library.is_empty(),
            "Boundary condition library is empty"
        );

        // Compact pretty summary (human-readable)
        println!("Parsed {} boundary conditions:", bc_library.len());
        for (i, bc) in bc_library.iter().enumerate() {
            println!(
                "  {}: '{}' [type={}] h={:.3} temp={:.3} heatflux={:.3} color={:?} tf={:.3} hr={:.3}",
                i, bc.name.text, bc.type_id, bc.h, bc.temp, bc.heatflux, bc.color, bc.tf, bc.hr
            );
        }

        // Spot checks / assertions
        assert_eq!(bc_library.len(), 5, "expected 5 boundary conditions");

        let b0 = &bc_library[0];
        assert!(b0.name.text.contains("Glazing Cavity"));
        assert_eq!(b0.type_id, 6);
        assert_relative_eq!(b0.emissivity_modifier, 1.0, epsilon = 1e-6);
        assert_relative_eq!(b0.relative_humidity, 50.0, epsilon = 1e-6);

        let b1 = &bc_library[1];
        assert!(b1.name.text.contains("Adiabatic"));
        assert_eq!(b1.type_id, 0);
        assert_eq!(b1.color, [0, 0, 0, 0]);

        let b2 = &bc_library[2];
        assert!(b2.name.text.contains("NFRC"));
        assert_relative_eq!(b2.h, 26.0, epsilon = 0.01);
        assert_relative_eq!(b2.temp, -18.0, epsilon = 0.01);

        let b3 = &bc_library[3];
        assert!(b3.name.text.contains("Double Clear"));
        assert_eq!(b3.type_id, 1);
        assert_relative_eq!(b3.h, 2.799959, epsilon = 1e-5);
        assert_relative_eq!(b3.hr, 4.5196047, epsilon = 1e-4);

        let b4 = bc_library.last().unwrap();
        assert_eq!(b4.name.text, "");
        assert_relative_eq!(b4.h, -1.0, epsilon = 1e-6);
    }
}
