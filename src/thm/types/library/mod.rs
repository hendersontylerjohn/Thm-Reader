use binrw::{binrw, BinRead, BinResult, BinWrite, Endian};
use serde::Serialize;
use std::io::{Read, Seek, SeekFrom, Write};

pub mod bc;
pub mod gas;
pub mod material;

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct ThmLibrary {
    pub gases: gas::GasLibrary,

    #[br(parse_with = read_list, args([0x10, 0xBB]))]
    #[bw(write_with = write_list)]
    pub materials: Vec<material::Material>,

    #[br(parse_with = read_list, args([0x07, 0xBB]))]
    #[bw(write_with = write_list)]
    pub bcs: Vec<bc::BoundaryCondition>,
}

impl Default for ThmLibrary {
    fn default() -> Self {
        Self::new()
    }
}

impl ThmLibrary {
    pub fn new() -> Self {
        Self {
            gases: gas::GasLibrary {
                header: gas::GasLibraryHeader::new(),
                gases: vec![],
            },
            materials: vec![],
            bcs: vec![],
        }
    }
}

fn read_list<R, T>(reader: &mut R, endian: Endian, args: ([u8; 2],)) -> BinResult<Vec<T>>
where
    R: Read + Seek,
    T: for<'a> BinRead<Args<'a> = ()>,
{
    let target_magic = args.0;
    let mut items = Vec::new();

    loop {
        let pos = reader.stream_position()?;
        let mut marker = [0u8; 2];

        if reader.read_exact(&mut marker).is_err() {
            break;
        }

        if marker == target_magic {
            reader.seek(SeekFrom::Start(pos))?;
            items.push(T::read_options(reader, endian, ())?);
        } else {
            reader.seek(SeekFrom::Start(pos))?;
            break;
        }
    }
    Ok(items)
}

pub fn write_list<W, T>(items: &Vec<T>, writer: &mut W, endian: Endian, _args: ()) -> BinResult<()>
where
    W: Write + Seek,
    T: for<'a> BinWrite<Args<'a> = ()>,
{
    for item in items {
        item.write_options(writer, endian, ())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_thm_library_empty_round_trip() {
        // Create a library with minimal data
        let original = ThmLibrary {
            gases: gas::GasLibrary {
                header: gas::GasLibraryHeader::new(),
                gases: vec![gas::Gas::new_void()],
            },
            materials: vec![material::Material::new_solid(
                "Wood",
                0.1,
                0.9,
                [0, 0, 0, 0],
            )],
            bcs: vec![bc::BoundaryCondition::new_default(/*"Indoor", 1, 8.0, 20.0)*/)],
        };

        let mut buffer = Cursor::new(Vec::new());
        original
            .write_le(&mut buffer)
            .expect("Failed to write library");

        let bytes = buffer.into_inner();
        let mut reader = Cursor::new(bytes);
        let decoded = ThmLibrary::read_le(&mut reader).expect("Failed to read library");

        assert_eq!(decoded.materials.len(), 1);
        assert_eq!(decoded.bcs.len(), 1);
        assert_eq!(decoded.materials[0].name.text, "Wood");
    }
}
