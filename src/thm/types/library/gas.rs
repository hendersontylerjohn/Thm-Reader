use crate::thm::types::common::PascalWideString;
use binrw::{binrw, BinRead, BinResult, BinWrite};
use serde::Serialize;
use std::io::SeekFrom;

#[binrw]
#[derive(Debug, Serialize)]
#[br(little)]
pub struct GasLibrary {
    pub header: GasLibraryHeader,

    #[br(parse_with = read_gases)]
    #[bw(write_with = write_gases)]
    pub gases: Vec<Gas>,
}

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct GasLibraryHeader {
    #[brw(magic = b"\x02\xBB")]
    pub marker: (),

    pub reserved1: [u8; 6],

    pub flag1: i16,
    pub flag2: i16,
    pub reserved2: [u8; 4],

    pub default1: f32,
    pub default2: f32,
    pub default3: f32,

    pub reserved3: [u8; 8],
}

impl Default for GasLibraryHeader {
    fn default() -> Self {
        Self::new()
    }
}

impl GasLibraryHeader {
    pub fn new() -> Self {
        Self {
            marker: (),
            reserved1: [0u8; 6],
            flag1: 1,
            flag2: 1,
            reserved2: [0u8; 4],
            default1: 10.0,
            default2: 5.0,
            default3: 5.0,
            reserved3: [0u8; 8],
        }
    }
}

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct GasComponent {
    pub name: PascalWideString,
    pub fraction: f32,
    pub molecular_weight: f32,
    pub conductivity: (f32, f32, f32),
    pub viscosity: (f32, f32, f32),
    pub specific_heat: (f32, f32, f32),
    #[brw(pad_after = 6)]
    _pad: (),
}

impl GasComponent {
    /// Creates a standard gas component with the given properties.
    pub fn new(
        name: &str,
        fraction: f32,
        mol_weight: f32,
        cond: (f32, f32, f32),
        visc: (f32, f32, f32),
        spec_heat: (f32, f32, f32),
    ) -> Self {
        Self {
            name: PascalWideString::new(name),
            fraction,
            molecular_weight: mol_weight,
            conductivity: cond,
            viscosity: visc,
            specific_heat: spec_heat,
            _pad: (),
        }
    }
}

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct Gas {
    #[brw(magic = b"\x02\xBB")]
    pub name: PascalWideString,

    #[brw(pad_before = 2)]
    pub comp_count: i32, // Signed int to handle -1 (Void)

    #[br(parse_with = parse_components, args(comp_count))]
    #[bw(write_with = write_components, args(comp_count))]
    pub components: Vec<GasComponent>,
}

impl Gas {
    /// Creates a standard gas with multiple components.
    pub fn new(name: &str, components: Vec<GasComponent>) -> Self {
        Self {
            name: PascalWideString::new(name),
            comp_count: components.len() as i32,
            components,
        }
    }

    /// Creates a "Void" gas entry used as a terminator or empty slot.
    pub fn new_void() -> Self {
        Self {
            name: PascalWideString::new(""),
            comp_count: -1,
            components: Vec::new(),
        }
    }
}

#[binrw::parser(reader, endian)]
fn parse_components(comp_count: i32) -> BinResult<Vec<GasComponent>> {
    let mut components = Vec::new();

    if comp_count > 0 {
        reader.seek(SeekFrom::Current(8))?;

        for _ in 0..comp_count {
            components.push(GasComponent::read_options(reader, endian, ())?);
        }
    } else if comp_count == -1 {
        // "Void" gas detected
        reader.seek(SeekFrom::Current(10))?;
    }

    Ok(components)
}

#[binrw::writer(writer, endian)]
fn write_components(components: &Vec<GasComponent>, comp_count: &i32) -> BinResult<()> {
    if *comp_count > 0 {
        writer.write_all(&[0u8; 8])?;
        for comp in components {
            comp.write_options(writer, endian, ())?;
        }
    } else if *comp_count == -1 {
        writer.write_all(&[0u8; 10])?;
    }
    Ok(())
}

#[binrw::parser(reader, endian)]
pub fn read_gases() -> BinResult<Vec<Gas>> {
    let mut gases = Vec::new();

    loop {
        let pos = reader.stream_position()?;
        let mut marker = [0u8; 2];

        if reader.read_exact(&mut marker).is_err() {
            break;
        }

        if marker == [0x02, 0xBB] {
            reader.seek(SeekFrom::Start(pos))?;
            gases.push(Gas::read_options(reader, endian, ())?);
        } else {
            reader.seek(SeekFrom::Start(pos))?;
            break;
        }
    }
    Ok(gases)
}

#[binrw::writer(writer, endian)]
pub fn write_gases(gases: &Vec<Gas>) -> BinResult<()> {
    for gas in gases {
        gas.write_options(writer, endian, ())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;
    use binrw::BinRead;
    use std::io::Cursor;

    #[test]
    fn test_gas_library_round_trip() {
        let hex_data = hex_literal::hex!(
            "02 BB 00 00 00 00 00 00 01 00 01 00 00 00 00 00 00 00 20 41 00 00 A0 40 00 00 A0 40 00 00 00 00 00 00 00 00 02 BB FF FE FF 03 41 00 69 00 72 00 0C 00 01 00 00 00 00 00 00 00 01 00 00 00 FF FE FF 03 41 00 69 00 72 00 00 00 80 3F 8F C2 E7 41 F1 48 3C 3B 2F BD A2 38 00 00 00 00 A7 D8 79 36 E0 2B 54 33 00 00 00 00 2B AF 7A 44 9A EA 49 3C 00 00 00 00 00 00 00 00 00 00 02 BB FF FE FF 00 00 00 FF FF FF FF 00 00 00 00 00 00 00 00 00 00"
        );

        let mut reader = Cursor::new(hex_data);
        let library = GasLibrary::read_le(&mut reader).expect("Failed to read GasLibrary");
        assert_eq!(library.gases.len(), 2);

        let mut write_buf = Cursor::new(Vec::new());
        library
            .write_le(&mut write_buf)
            .expect("Failed to write GasLibrary");
        let written_bytes = write_buf.into_inner();

        let mut reader2 = Cursor::new(written_bytes);
        let library_final = GasLibrary::read_le(&mut reader2).expect("Failed to re-read");

        let air = &library_final.gases[0];
        assert_eq!(air.name.text, "Air");
        assert_eq!(air.components[0].molecular_weight, 28.97);

        let void = &library_final.gases[1];
        assert_eq!(void.comp_count, -1);
        assert_eq!(void.components.len(), 0);
    }

    #[test]
    fn test_gas_library() {
        let hex_data = hex_literal::hex!(
            "02 BB 00 00 00 00 00 00 01 00 01 00 00 00 00 00 00 00 20 41 00 00 A0 40 00 00 A0 40 00 00 00 00 00 00 00 00 02 BB FF FE FF 03 41 00 69 00 72 00 0C 00 01 00 00 00 00 00 00 00 01 00 00 00 FF FE FF 03 41 00 69 00 72 00 00 00 80 3F 8F C2 E7 41 F1 48 3C 3B 2F BD A2 38 00 00 00 00 A7 D8 79 36 E0 2B 54 33 00 00 00 00 2B AF 7A 44 9A EA 49 3C 00 00 00 00 00 00 00 00 00 00 02 BB FF FE FF 00 00 00 FF FF FF FF 00 00 00 00 00 00 00 00 00 00"
        );

        let mut reader = Cursor::new(hex_data);
        let gas_library: GasLibrary = GasLibrary::read_le(&mut reader).unwrap();

        println!("GasLibrary default1: {:?}", gas_library.header.default1);
        for (i, gas) in gas_library.gases.iter().enumerate() {
            println!(
                "Gas {}: name='{}' comp_count={}",
                i, gas.name.text, gas.comp_count
            );
            for (j, comp) in gas.components.iter().enumerate() {
                println!(
                    "  Component {}: name='{}' fraction={} mw={}",
                    j, comp.name.text, comp.fraction, comp.molecular_weight
                );
                println!("    conductivity: {:?}", comp.conductivity);
                println!("    viscosity: {:?}", comp.viscosity);
                println!("    specific_heat: {:?}", comp.specific_heat);
            }
        }

        assert_eq!(gas_library.gases.len(), 2);

        let g0 = &gas_library.gases[0];
        assert_eq!(g0.name.text, "Air");
        assert_eq!(g0.comp_count, 1);

        let c0 = &g0.components[0];
        assert_relative_eq!(c0.fraction, 1.0, epsilon = 0.0001);
        assert_relative_eq!(c0.molecular_weight, 28.97, epsilon = 0.001);
        assert_relative_eq!(c0.conductivity.0, 0.002873, epsilon = 1e-6);
        assert_relative_eq!(c0.conductivity.1, 7.76e-5, epsilon = 1e-8);
        assert_relative_eq!(c0.viscosity.0, 3.723e-6, epsilon = 1e-9);
        assert_relative_eq!(c0.specific_heat.0, 1002.737, epsilon = 0.001);

        let g1 = &gas_library.gases[1];
        assert_eq!(g1.name.text, "");
        assert_eq!(g1.comp_count, -1);
    }
}
