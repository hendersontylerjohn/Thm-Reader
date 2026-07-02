use binrw::{binrw, parser, BinRead, BinWrite};
use std::fs::File;
use std::io::{BufWriter, SeekFrom};
use std::path::Path;

pub mod types;

use self::types::common::SentinelString;
use self::types::header;
use self::types::igu;
use self::types::library;
use self::types::polygon::Polygon;

#[binrw]
#[derive(Debug, serde::Serialize)]
#[brw(little)]
pub struct ThmFile {
    pub header: header::ThmHeader,

    #[br(parse_with = maybe_read_polygons_sentinel)]
    #[bw(write_with = write_polygons_sentinel)]
    pub polygons_sentinel: Option<SentinelString>,

    #[br(parse_with = read_polygons_if_sentinel_exists, args(polygons_sentinel.is_some(), header.file_config.num_polygons as usize))]
    #[bw(write_with = write_polygons_with_sentinels)]
    pub polygons: Vec<Polygon>,

    #[br(parse_with = maybe_read_igu_sentinel)]
    #[bw(write_with = write_igu_sentinel)]
    pub igu_sentinel: Option<(SentinelString, u16)>,

    #[br(parse_with = read_igu_if_sentinel_exists, args(igu_sentinel.is_some(), igu_sentinel.as_ref().map(|(_, count)| *count).unwrap_or(0)))]
    #[bw(write_with = write_igu_data, args(&self.polygons))]
    pub igus: Option<Vec<igu::IguData>>,

    pub library: library::ThmLibrary,

    // The footer is not asserted on read: THERM rewrites these bytes after
    // running a simulation, so a fixed-value assert would reject legitimate
    // post-simulation files. We always write the canonical footer on output.
    #[bw(calc = [0xFF, 0xFF, 0x01, 0xBB, 0x02, 0x00, 0x00, 0x00])]
    pub file_footer: [u8; 8],
}

impl ThmFile {
    /// Writes the THM data to a file at the specified path.
    pub fn write_to_path<P: AsRef<Path>>(&self, path: P) -> std::io::Result<()> {
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);

        self.write_le(&mut writer)
            .map_err(|e| std::io::Error::other(e.to_string()))
    }
}

// Polygons

#[binrw::writer(writer, endian)]
fn write_polygons_sentinel(sentinel: &Option<SentinelString>) -> binrw::BinResult<()> {
    // Only write if it's not empty
    if let Some(s) = sentinel {
        if !s.text.is_empty() {
            s.write_options(writer, endian, ())?;
        }
    }
    Ok(())
}

#[binrw::writer(writer, endian)]
fn write_polygons_with_sentinels(polygons: &Vec<Polygon>) -> binrw::BinResult<()> {
    if polygons.is_empty() {
        writer.write_all(&[0x00, 0x00])?;
        return Ok(());
    }

    for poly in polygons {
        poly.write_options(writer, endian, ())?;

        let marker: Option<&Vec<u8>> = match poly {
            Polygon::Material(m) => Some(&m.next_flag),
            _ => None,
        };

        // Write the boundary condition sentinel before writing the rest of the polygons
        if let Some(marker_vec) = marker {
            if marker_vec.is_empty() {
                // Write the CPolyBC sentinel immediately after
                let bc_sentinel = SentinelString::new("CPolyBC", 2);
                bc_sentinel.write_options(writer, endian, ())?;
            }
        }
    }
    Ok(())
}

#[parser(reader, endian)]
fn read_polygons_if_sentinel_exists(
    exists: bool,
    num_polygons: usize,
) -> binrw::BinResult<Vec<Polygon>> {
    // num_polygons is cast from i16; a negative source value wraps to a huge usize
    // (e.g. -1i16 as usize == usize::MAX on 64-bit). Guard before Vec::with_capacity.
    const MAX_POLYGON_COUNT: usize = 32_767; // i16::MAX
    if num_polygons > MAX_POLYGON_COUNT {
        return Err(binrw::Error::Custom {
            pos: reader.stream_position()?,
            err: Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "polygon count {num_polygons} exceeds i16::MAX ({MAX_POLYGON_COUNT}) \
                     â€” file may be corrupted (negative i16 wrapped to usize)"
                ),
            )),
        });
    }
    if !exists || num_polygons == 0 {
        reader.seek(SeekFrom::Current(2))?;
        return Ok(Vec::new());
    }
    let mut polygons = Vec::with_capacity(num_polygons);

    for _ in 0..num_polygons {
        let poly = Polygon::read_options(reader, endian, ())?;
        polygons.push(poly);

        let mut marker = [0u8; 2];
        let pos_before_peek = reader.stream_position()?;

        if reader.read_exact(&mut marker).is_ok() && marker == [0xFF, 0xFF] {
            reader.seek(SeekFrom::Start(pos_before_peek))?;
            let _boundary_sentinel = SentinelString::read_options(reader, endian, ())?;
        }
    }

    // After all polygons, check for a final boundary sentinel marker
    let mut marker = [0u8; 2];
    let pos_before_peek = reader.stream_position()?;
    if reader.read_exact(&mut marker).is_ok() {
        if marker == [0xFF, 0xFF] {
            reader.seek(SeekFrom::Start(pos_before_peek))?;
            let sentinel = SentinelString::read_options(reader, endian, ())?;
            if sentinel.text == "CGlazingSystem" {
                // Back out to before we read the sentinel so we can parse it later
                reader.seek(SeekFrom::Start(pos_before_peek - 2))?;
                return Ok(polygons);
            }
        } else {
            // No sentinel; rewind to before the peek
            reader.seek(SeekFrom::Start(pos_before_peek))?;
        }
    }

    Ok(polygons)
}

#[binrw::parser(reader, endian)]
fn maybe_read_polygons_sentinel() -> binrw::BinResult<Option<SentinelString>> {
    use std::io::SeekFrom;
    let pos = reader.stream_position()?;
    let mut marker = [0u8; 2];

    if reader.read_exact(&mut marker).is_ok() && marker == [0xFF, 0xFF] {
        reader.seek(SeekFrom::Start(pos))?;
        let s = SentinelString::read_options(reader, endian, ())?;
        if s.text == "CPolyMaterial" {
            return Ok(Some(s));
        }
    }

    reader.seek(SeekFrom::Start(pos))?;
    Ok(None)
}

// Glazing

#[parser(reader, endian)]
fn maybe_read_igu_sentinel() -> binrw::BinResult<Option<(SentinelString, u16)>> {
    let pos = reader.stream_position()?;
    // Get the 2 byte igu count
    let mut buf = [0u8; 2];
    reader.read_exact(&mut buf)?;
    let igu_count: u16 = u16::from_le_bytes(buf);

    let mut marker = [0u8; 2];

    if reader.read_exact(&mut marker).is_ok() && marker == [0xFF, 0xFF] {
        reader.seek(SeekFrom::Start(pos + 2))?;
        let s = SentinelString::read_options(reader, endian, ())?;
        if s.text == "CGlazingSystem" {
            return Ok(Some((s, igu_count)));
        }
    }

    // No IGU sentinel found, rewind so the data parser can handle the skip
    reader.seek(SeekFrom::Start(pos))?;
    Ok(None)
}

#[binrw::parser(reader, endian)]
fn read_igu_if_sentinel_exists(
    exists: bool,
    igu_count: u16,
) -> binrw::BinResult<Option<Vec<igu::IguData>>> {
    if !exists {
        return Ok(None);
    }

    let mut igus = Vec::<igu::IguData>::with_capacity(igu_count as usize);

    for i in 0..igu_count {
        let data = igu::IguData::read_options(reader, endian, ())?;
        igus.push(data);
        // Skip the 4 byte separator between IGUs (not after last one)
        if i < igu_count - 1 {
            reader.seek(SeekFrom::Current(4))?;
        }
    }
    // Skip two bytes to line up with library
    reader.seek(SeekFrom::Current(2))?;
    Ok(Some(igus))
}

#[binrw::writer(writer, endian)]
fn write_igu_sentinel(sentinel: &Option<(SentinelString, u16)>) -> binrw::BinResult<()> {
    if let Some((s, igu_count)) = sentinel {
        if *igu_count > 0 {
            s.write_options(writer, endian, ())?;
        }
    }
    Ok(())
}

#[binrw::writer(writer, endian)]
fn write_igu_data(
    igus: &Option<Vec<igu::IguData>>,
    polygons: &Vec<Polygon>,
) -> binrw::BinResult<()> {
    match igus {
        Some(igu_list) => {
            let poly_count = polygons.len() as u16;
            let bc_exists = polygons.iter().any(|p| matches!(p, Polygon::Boundary(_)));

            let reference_count = poly_count + if bc_exists { 1 } else { 0 } + 2;
            let hex_count = reference_count.to_le_bytes();
            let igu_object_count: [u8; 2] = [
                hex_count[0],
                if hex_count[1] > 0 {
                    hex_count[1] | 0x80
                } else {
                    0x80
                },
            ];

            for (i, data) in igu_list.iter().enumerate() {
                data.write_options(writer, endian, ())?;
                writer.write_all(&[0x00, 0x00])?;
                // Write the 2 byte separator between IGUs (not after last one)
                if i < igu_list.len() - 1 {
                    writer.write_all(&igu_object_count)?;
                }
            }
        }
        None => {
            // Write the 2-byte empty marker [00, 00]
            //writer.write_all(&[0x00, 0x00])?;
        }
    }
    Ok(())
}
