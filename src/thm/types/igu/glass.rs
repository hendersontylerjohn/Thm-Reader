use crate::thm::types::common::PascalWideString;
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Serialize)]
#[brw(little)]
pub struct Pane {
    pub id: u32,
    pub name: PascalWideString,
    pub thickness: f32,
    pub conductivity: f32,
    pub temps: (f32, f32),        // (Front Back
    pub emissivities: (f32, f32), // (Front Back)
}

impl Pane {
    pub fn new(
        id: u32,
        name: String,
        thickness: f32,
        conductivity: f32,
        temps: (f32, f32),
        emissivities: (f32, f32),
    ) -> Self {
        Self {
            id,
            name: PascalWideString::new(&name),
            thickness,
            conductivity,
            temps,
            emissivities,
        }
    }
}
