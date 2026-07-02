use crate::thm::types::common::PascalWideString;
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct Gas {
    pub index: u32,
    pub name: PascalWideString,
    pub ratio: f32,
    pub mol_weight: f32,
    pub conductivity: (f32, f32, f32),  // a, b, c
    pub viscosity: (f32, f32, f32),     // a, b, c
    pub specific_heat: (f32, f32, f32), // a, b, c
}

impl Gas {
    pub fn new(
        index: u32,
        name: String,
        ratio: f32,
        mol_weight: f32,
        conductivity: (f32, f32, f32),
        viscosity: (f32, f32, f32),
        specific_heat: (f32, f32, f32),
    ) -> Self {
        Self {
            index,
            name: PascalWideString::new(&name),
            ratio,
            mol_weight,
            conductivity,
            viscosity,
            specific_heat,
        }
    }
}

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct GasMixture {
    #[brw(pad_before = 2)] // Unknown bytes
    pub cavity_width: f32,
    pub cavity_keff: f32,
    pub nominal_thickness_flag: f32,
    pub cavity_keff2: f32,

    #[brw(magic = b"\x02\xBB")]
    pub name: PascalWideString,

    #[brw(pad_before = 2)]
    pub num_gases: i16,

    #[brw(pad_before = 2)]
    #[bw(calc = 1)]
    pub _gasses_flag: u32,

    #[br(count = num_gases)]
    pub gases: Vec<Gas>,

    #[brw(pad_after = 4)]
    _padding: (),
}

impl GasMixture {
    pub fn new(
        name: String,
        cavity_width: f32,
        cavity_keff: f32,
        num_gases: i16,
        gases: Vec<Gas>,
    ) -> Self {
        Self {
            cavity_width,
            cavity_keff,
            nominal_thickness_flag: -1.0,
            cavity_keff2: cavity_keff,
            name: PascalWideString::new(&name),
            num_gases,
            gases,
            _padding: (),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::GasMixture;
    use binrw::BinRead;
    use std::io::Cursor;

    #[test]
    fn test_gas_mixture_read() {
        let hex_data = hex_literal::hex!(
            "00 00 33 33 4B 41 D7 28 76 3D 00 00 80 BF D7 28 76 3D 02 BB FF FE FF 1A 41 00 69 00 72 00 20 00 28 00 35 00 25 00 29 00 20 00 2F 00 20 00 41 00 72 00 67 00 6F 00 6E 00 20 00 28 00 39 00 35 00 25 00 29 00 20 00 4D 00 69 00 78 00 00 00 02 00 00 00 06 00 00 00 01 00 00 00 FF FE FF 03 41 00 69 00 72 00 CD CC 4C 3D 8F C2 E7 41 F1 48 3C 3B 2F BD A2 38 00 00 00 00 A7 D8 79 36 E0 2B 54 33 00 00 00 00 2B AF 7A 44 9A EA 49 3C 00 00 00 00 02 00 00 00 FF FE FF 05 41 00 72 00 67 00 6F 00 6E 00 33 33 73 3F C1 CA 1F 42 F0 BF 15 3B F7 F6 57 38 00 00 00 00 C7 C2 62 36 BF 88 8A 33 00 00 00 00 6D 7B 02 44 00 00 00 00 00 00 00 00 00 00 00 00"
        );

        let mut reader = Cursor::new(hex_data);
        let gas_mixture: GasMixture = GasMixture::read_le(&mut reader).unwrap();

        println!("{:#?}", gas_mixture);

        assert_eq!(gas_mixture.num_gases, 2);
        assert_eq!(gas_mixture.gases.len(), 2);
        assert_eq!(gas_mixture.name.text, "Air (5%) / Argon (95%) Mix");
        assert_eq!(gas_mixture.gases[0].name.text, "Air");
        assert_eq!(gas_mixture.gases[1].name.text, "Argon");
    }
}
