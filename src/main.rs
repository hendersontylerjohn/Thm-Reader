use binrw::BinRead;
use clap::Parser;
use std::fs::File;
use std::path::PathBuf;
use thm_reader::thm::ThmFile;

/// Read a THERM 7.x `.thm` binary file into Rust structures and optionally
/// dump a JSON representation.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// Input `.thm` file.
    input: PathBuf,

    /// Write a JSON serialization of the parsed file to this path.
    /// If omitted, a one-line summary is printed to stdout.
    #[arg(short, long)]
    json: Option<PathBuf>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let mut file = File::open(&cli.input)?;
    let thm = ThmFile::read_le(&mut file)?;

    let title = thm.header.file_info.title.text.as_str();
    let num_polygons = thm.header.file_config.num_polygons;
    let igu_count = thm.igus.as_ref().map(|v| v.len()).unwrap_or(0);

    println!("file:        {}", cli.input.display());
    println!("title:       {}", title);
    println!(
        "polygons:    {} (header reports {})",
        thm.polygons.len(),
        num_polygons
    );
    println!("materials:   {}", thm.library.materials.len());
    println!("boundaries:  {}", thm.library.bcs.len());
    println!("gases:       {}", thm.library.gases.gases.len());
    println!("igu systems: {}", igu_count);

    if let Some(json_path) = &cli.json {
        let serialized = serde_json::to_string_pretty(&thm)?;
        std::fs::write(json_path, serialized)?;
        eprintln!("wrote JSON to {}", json_path.display());
    }

    Ok(())
}
