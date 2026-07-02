pub mod gap;
pub mod glass;

use self::gap::GasMixture;
use self::glass::Pane;
use crate::thm::types::common::PascalWideString;
use binrw::{binrw, BinRead, BinResult, BinWrite, Endian};
use serde::Serialize;
use std::io::{Read, Seek};

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct IguData {
    //#[br(pad_before = 8)] // Data type + unknown bytes
    #[bw(calc = [0x16, 0xBB])]
    pub data_type: [u8; 2],

    pub id: u32,
    pub index: u16,

    pub name: PascalWideString,
    pub num_lites: i16,

    // Optical/Thermal Data
    pub uval_winter: f32,
    pub uval_summer: f32,
    // Winter, Summer
    pub hin: (f32, f32),
    pub hout: (f32, f32),
    pub hcin: (f32, f32),
    pub hrin: (f32, f32),
    pub hcout: (f32, f32),
    pub hrout: (f32, f32),
    pub inside_air_temps: (f32, f32),  // UFac, SHGC
    pub outside_air_temps: (f32, f32), // UFac, SHGC

    #[brw(pad_before = 8)]
    #[br(parse_with = parse_panes, args(num_lites))]
    #[bw(write_with = write_panes)]
    pub panes: Vec<Pane>,

    #[br(parse_with = parse_gaps, args(num_lites))]
    #[bw(write_with = write_gaps)]
    pub gaps: Vec<GapSummary>,

    pub cavity_height: f32,

    // Has to do with the rotation. If not set for head will result in 0.0 rotation and faulty values for Edge calc
    pub head_flag: [u8; 2],

    #[bw(calc = [0x01, 0x00])]
    pub nominal_thickness_flag: [u8; 2],

    pub imported_bc_exterior: PascalWideString,
    pub imported_bc_interior: PascalWideString,

    // Not sure what these do
    #[bw(calc = [0x00, 0x00, 0x03, 0x00, 0x04, 0x00, 0x03, 0x00])]
    pub _unknown_boundary_flags: [u8; 8],

    pub db_path: PascalWideString,
    pub sightline_distance: f32,
    pub edge_distance: f32,

    #[br(count = num_lites)] // Flags and unknown bytes
    #[bw(calc = vec![0u16; *num_lites as usize])]
    _unknown_leading_padding: Vec<u16>,
    #[bw(calc = 1.0)]
    _unknown_glazing_flag1: f32,
    #[bw(calc = 1.0)]
    _unknown_glazing_flag2: f32,
    #[bw(calc = 1.0)]
    _unknown_glazing_flag3: f32,
    #[bw(calc = 1.0)]
    _unknown_glazing_flag4: f32,

    #[brw(pad_before = 20-2*(num_lites-1))]
    #[br(count = (num_lites-1).max(0))]
    _unknown_flags: Vec<u16>,

    pub glz_sys_height: f32,

    #[brw(pad_before = 26)] // Unknown bytes
    #[br(count = (num_lites -1).max(0))]
    _unknown_lite_data: Vec<[u8; 24]>,

    pub edge_bc_name: PascalWideString,

    #[br(count = num_lites - 1)]
    pub gas_mixtures: Vec<GasMixture>,
}

impl IguData {
    pub fn new(
        id: u32,
        index: u16,
        name: String,
        uval_winter: f32,
        uval_summer: f32,
        hin: (f32, f32),
        hout: (f32, f32),
        hcin: (f32, f32),
        hcout: (f32, f32),
        hrin: (f32, f32),
        hrout: (f32, f32),
        ufactor_air_temp: (f32, f32),
        shgc_air_temp: (f32, f32),
        cavity_height: f32,
        imported_bc_exterior: String,
        imported_bc_interior: String,
        db_path: String,
        sightline_distance: f32,
        edge_distance: f32,
        glz_sys_height: f32,
        edge_bc_name: String,
        gas_mixtures: Vec<GasMixture>,
        panes: Vec<Pane>,
        gaps: Vec<GapSummary>,
        head_flag: [u8; 2],
    ) -> Self {
        let num_lites = panes.len() as i16;
        let gap_count = (num_lites - 1).max(0) as usize;

        Self {
            id,
            index,
            name: PascalWideString::new(&name),
            num_lites: panes.len() as i16,
            uval_winter,
            uval_summer,
            hin,
            hout,
            hcin,
            hrin,
            hcout,
            hrout,
            inside_air_temps: (ufactor_air_temp.0, shgc_air_temp.0),
            outside_air_temps: (ufactor_air_temp.1, shgc_air_temp.1),
            panes,
            gaps,
            cavity_height,
            imported_bc_exterior: PascalWideString::new(&imported_bc_exterior),
            imported_bc_interior: PascalWideString::new(&imported_bc_interior),
            db_path: PascalWideString::new(&db_path),
            sightline_distance,
            edge_distance,
            glz_sys_height,
            edge_bc_name: PascalWideString::new(&edge_bc_name),
            gas_mixtures,
            _unknown_flags: vec![0u16; gap_count],
            _unknown_lite_data: vec![[0u8; 24]; gap_count],
            head_flag,
        }
    }
}

#[binrw]
#[derive(Debug, serde::Serialize)]
pub struct GapSummary {
    pub id: u32,
    pub width: f32,
    #[brw(ignore)]
    pub unknown_string: String,
}

impl GapSummary {
    pub fn new(id: u32, width: f32) -> Self {
        Self {
            id,
            width,
            unknown_string: String::new(),
        }
    }
}

fn parse_panes<R: Read + Seek>(
    reader: &mut R,
    endian: Endian,
    args: (i16,),
) -> BinResult<Vec<Pane>> {
    let count = args.0 as usize;

    let ids: Vec<u32> =
        Vec::<u32>::read_options(reader, endian, binrw::VecArgs { count, inner: () })?;
    let names: Vec<PascalWideString> =
        Vec::<PascalWideString>::read_options(reader, endian, binrw::VecArgs { count, inner: () })?;
    let thicknesses: Vec<f32> =
        Vec::<f32>::read_options(reader, endian, binrw::VecArgs { count, inner: () })?;
    let conductivities: Vec<f32> =
        Vec::<f32>::read_options(reader, endian, binrw::VecArgs { count, inner: () })?;

    let mut temps = Vec::with_capacity(count);
    for _ in 0..count {
        temps.push((
            f32::read_options(reader, endian, ())?,
            f32::read_options(reader, endian, ())?,
        ));
    }

    let mut emissivities = Vec::with_capacity(count);
    for _ in 0..count {
        emissivities.push((
            f32::read_options(reader, endian, ())?,
            f32::read_options(reader, endian, ())?,
        ));
    }

    Ok(ids
        .into_iter()
        .zip(names)
        .zip(thicknesses)
        .zip(conductivities)
        .zip(temps)
        .zip(emissivities)
        .map(
            |(((((id, name), thickness), conductivity), temps), emissivities)| Pane {
                id,
                name,
                thickness,
                conductivity,
                temps,
                emissivities,
            },
        )
        .collect())
}

fn parse_gaps<R: Read + Seek>(
    reader: &mut R,
    endian: Endian,
    args: (i16,),
) -> BinResult<Vec<GapSummary>> {
    let count = (args.0 - 1).max(0) as usize;
    if count == 0 {
        return Ok(vec![]);
    }

    let ids: Vec<u32> =
        Vec::<u32>::read_options(reader, endian, binrw::VecArgs { count, inner: () })?;
    let widths: Vec<f32> =
        Vec::<f32>::read_options(reader, endian, binrw::VecArgs { count, inner: () })?;

    for _ in 0..count {
        reader.seek(std::io::SeekFrom::Current(4))?;
    }

    let mut strings = Vec::with_capacity(count);
    for _ in 0..count {
        strings.push(PascalWideString::read_options(reader, endian, ())?.text);
    }

    Ok(ids
        .into_iter()
        .zip(widths)
        .zip(strings)
        .map(|((id, width), unknown_string)| GapSummary {
            id,
            width,
            unknown_string,
        })
        .collect())
}

#[binrw::writer(writer, endian)]
fn write_panes(panes: &Vec<Pane>) -> binrw::BinResult<()> {
    for pane in panes {
        pane.id.write_options(writer, endian, ())?;
    }
    for pane in panes {
        pane.name.write_options(writer, endian, ())?;
    }
    for pane in panes {
        pane.thickness.write_options(writer, endian, ())?;
    }
    for pane in panes {
        pane.conductivity.write_options(writer, endian, ())?;
    }

    for pane in panes {
        pane.temps.0.write_options(writer, endian, ())?;
        pane.temps.1.write_options(writer, endian, ())?;
    }
    // Write Emissivities (Pairs)
    for pane in panes {
        pane.emissivities.0.write_options(writer, endian, ())?;
        pane.emissivities.1.write_options(writer, endian, ())?;
    }
    Ok(())
}

#[binrw::writer(writer, endian)]
fn write_gaps(gaps: &Vec<GapSummary>) -> binrw::BinResult<()> {
    if gaps.is_empty() {
        return Ok(());
    }

    for gap in gaps {
        gap.id.write_options(writer, endian, ())?;
    }
    for gap in gaps {
        gap.width.write_options(writer, endian, ())?;
    }

    for _ in gaps {
        writer.write_all(&[0u8; 4])?;
    }

    // Write the strings
    for gap in gaps {
        let p_string = PascalWideString::new(&gap.unknown_string);
        p_string.write_options(writer, endian, ())?;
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
    fn test_parse_igu_data() {
        let hex_data = hex_literal::hex!(
            "16 BB 04 00 00 00 01 00 FF FE FF 17 44 00 6F 00 75 00 62 00 6C 00 65 00 20 00 43 00 6C 00 65 00 61 00 72 00 20 00 77 00 69 00 74 00 68 00 20 00 41 00 72 00 67 00 6F 00 6E 00 02 00 64 D7 24 40 62 10 2F 40 DE 39 EA 40 54 3C F7 40 BA D4 E9 41 04 F6 A3 41 87 32 33 40 2D CC 1F 40 9A A0 90 40 3D 56 A7 40 00 00 D0 41 00 00 70 41 CC A5 4E 40 11 D8 AF 40 00 00 A8 41 00 00 C0 41 00 00 90 C1 00 00 00 42 00 00 00 00 00 00 00 00 66 00 00 00 66 00 00 00 FF FE FF 0B 43 00 4C 00 45 00 41 00 52 00 5F 00 33 00 2E 00 44 00 41 00 54 00 FF FE FF 0B 43 00 4C 00 45 00 41 00 52 00 5F 00 33 00 2E 00 44 00 41 00 54 00 6F 12 43 40 6F 12 43 40 00 00 80 3F 00 00 80 3F 60 03 69 C1 40 1D 64 C1 C0 0C DF 40 00 D9 E8 40 3D 0A 57 3F 3D 0A 57 3F 3D 0A 57 3F 3D 0A 57 3F 06 00 00 00 33 33 4B 41 00 00 00 00 FF FE FF 00 00 00 FA 43 00 00 01 00 FF FE FF 1A 69 00 67 00 75 00 3A 00 4E 00 46 00 52 00 43 00 20 00 31 00 30 00 30 00 2D 00 32 00 30 00 31 00 30 00 20 00 45 00 78 00 74 00 65 00 72 00 69 00 6F 00 72 00 FF FE FF 37 69 00 67 00 75 00 3A 00 44 00 6F 00 75 00 62 00 6C 00 65 00 20 00 43 00 6C 00 65 00 61 00 72 00 20 00 77 00 69 00 74 00 68 00 20 00 41 00 72 00 67 00 6F 00 6E 00 20 00 28 00 49 00 44 00 3A 00 34 00 29 00 20 00 55 00 2D 00 66 00 61 00 63 00 74 00 6F 00 72 00 20 00 49 00 6E 00 73 00 69 00 64 00 65 00 20 00 46 00 69 00 6C 00 6D 00 00 00 03 00 04 00 03 00 FF FE FF 25 43 00 3A 00 5C 00 55 00 73 00 65 00 72 00 73 00 5C 00 50 00 75 00 62 00 6C 00 69 00 63 00 5C 00 4C 00 42 00 4E 00 4C 00 5C 00 57 00 49 00 4E 00 44 00 4F 00 57 00 37 00 2E 00 38 00 5C 00 57 00 37 00 2E 00 6D 00 64 00 62 00 00 00 40 41 00 00 7E 42 00 00 00 00 00 00 80 3F 00 00 80 3F 00 00 80 3F 00 00 80 3F 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 16 43 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 FF FE FF 04 45 00 64 00 67 00 65 00 00 00 33 33 4B 41 D7 28 76 3D 00 00 80 BF D7 28 76 3D 02 BB FF FE FF 1A 41 00 69 00 72 00 20 00 28 00 35 00 25 00 29 00 20 00 2F 00 20 00 41 00 72 00 67 00 6F 00 6E 00 20 00 28 00 39 00 35 00 25 00 29 00 20 00 4D 00 69 00 78 00 00 00 02 00 00 00 06 00 00 00 01 00 00 00 FF FE FF 03 41 00 69 00 72 00 CD CC 4C 3D 8F C2 E7 41 F1 48 3C 3B 2F BD A2 38 00 00 00 00 A7 D8 79 36 E0 2B 54 33 00 00 00 00 2B AF 7A 44 9A EA 49 3C 00 00 00 00 02 00 00 00 FF FE FF 05 41 00 72 00 67 00 6F 00 6E 00 33 33 73 3F C1 CA 1F 42 F0 BF 15 3B F7 F6 57 38 00 00 00 00 C7 C2 62 36 BF 88 8A 33 00 00 00 00 6D 7B 02 44 00 00 00 00 00 00 00 00 00 00 00 00"
        );

        let mut reader = Cursor::new(hex_data);
        let igu = IguData::read_le(&mut reader).expect("Failed to parse IGU");

        println!("{:#?}", igu);

        assert_eq!(igu.num_lites, 2);
        assert_eq!(igu.panes.len(), 2);
        assert!(igu.name.text == "Double Clear with Argon");
        assert_relative_eq!(igu.uval_winter, 2.5756464, epsilon = 0.0001);
    }

    #[test]
    fn test_parse_gaps() {
        let hex_data = hex_literal::hex!("06 00 00 00 33 33 4B 41 00 00 00 00 FF FE FF 00");
        let mut reader = Cursor::new(hex_data);
        let gaps = parse_gaps(&mut reader, binrw::Endian::Little, (2,)).expect("Gap parse failed");

        for g in &gaps {
            println!(
                "Gap ID: {}, Width: {}, Unknown String: {}",
                g.id, g.width, g.unknown_string
            );
        }

        assert_eq!(gaps.len(), 1);
        assert_eq!(gaps[0].id, 6);
        assert_relative_eq!(gaps[0].width, 12.7);
        assert_eq!(gaps[0].unknown_string, "");
    }

    #[test]
    fn test_parse_panes() {
        let hex_data = hex_literal::hex!(
            "66 00 00 00 66 00 00 00 FF FE FF 0B 43 00 4C 00 45 00 41 00 52 00 5F 00 33 00 2E 00 44 00 41 00 54 00 FF FE FF 0B 43 00 4C 00 45 00 41 00 52 00 5F 00 33 00 2E 00 44 00 41 00 54 00 6F 12 43 40 6F 12 43 40 00 00 80 3F 00 00 80 3F 60 03 69 C1 40 1D 64 C1 C0 0C DF 40 00 D9 E8 40 3D 0A 57 3F 3D 0A 57 3F 3D 0A 57 3F 3D 0A 57 3F"
        );

        let mut reader = Cursor::new(hex_data);
        let panes =
            parse_panes(&mut reader, binrw::Endian::Little, (2,)).expect("Pane parse failed");

        for p in &panes {
            println!(
                "Pane ID: {}, 
            Name: {}, 
            Pane Thickness: {}, 
            Pane Conductivity: {}, 
            Pane Temp 0: {}, 
            Pane Temp 1: {}, 
            Pane Emissivity 0: {}, 
            Pane Emissivity 1: {}",
                p.id,
                p.name.text,
                p.thickness,
                p.conductivity,
                p.temps.0,
                p.temps.1,
                p.emissivities.0,
                p.emissivities.1
            );
        }

        assert_eq!(panes.len(), 2);
        assert_eq!(panes[0].id, 102);
        assert_eq!(panes[0].name.text, "CLEAR_3.DAT");
        assert_relative_eq!(panes[0].thickness, 3.048, epsilon = 0.0001);
        assert_relative_eq!(panes[0].conductivity, 1.0, epsilon = 0.0001);
        assert_relative_eq!(panes[0].temps.0, -14.563324, epsilon = 0.0001);
        assert_relative_eq!(panes[0].temps.1, -14.257141, epsilon = 0.0001);
        assert_relative_eq!(panes[0].emissivities.0, 0.84, epsilon = 0.0001);
        assert_relative_eq!(panes[0].emissivities.1, 0.84, epsilon = 0.0001);
    }
}
