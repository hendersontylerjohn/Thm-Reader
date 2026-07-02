# Thm Reader

A Rust library for reading and writing THERM 7.x binary `.thm` files.

Thm Reader deserializes the THERM `.thm` binary format into typed Rust structures
(header, polygons, IGU/glazing-system data, and the material / boundary-condition /
gas libraries) using [`binrw`](https://crates.io/crates/binrw). The parsed `ThmFile`
round-trips back to bytes and serializes to JSON via `serde` for inspection or
conversion.

## What it does

- **THM binary read**: Parse THERM 7.x `.thm` files into `ThmFile`.
- **THM binary write**: Re-serialize a `ThmFile` back to bytes (roundtrip).
- **Typed access**: Header, polygons (material / boundary, including cavity, frame,
  and glazing variants), IGU data (panes, gaps, gas mixtures, thermal coefficients),
  and library entries are exposed as plain Rust structs.
- **JSON export**: `ThmFile` derives `serde::Serialize`, so it can be written to JSON
  directly from the library or the CLI.

The parser is sentinel-driven: the polygon and IGU sections are each preceded by
marker bytes in the stream and are cleanly skipped when absent, so files without
glazing systems parse just as well as files with them.

## Status

Tested against THERM 7.8.71 on Windows. The binary read path is stable; the write
path reproduces bytes that THERM re-reads, though not every record field is fully
understood (some unknown/padding bytes are preserved as-is).

## Installation

Add it to your `Cargo.toml`:

```toml
[dependencies]
thm-reader = "0.1"
```

Or pull the latest from git:

```toml
thm-reader = { git = "https://github.com/hendersontylerjohn/Thm-Reader" }
```

## Library usage

**Read a `.thm` file:**

```rust
use thm_reader::thm::ThmFile;
use binrw::BinRead;
use std::fs::File;

let mut file = File::open("frame.thm")?;
let thm = ThmFile::read_le(&mut file)?;

println!("title:    {}", thm.header.file_info.title.text);
println!("polygons: {}", thm.polygons.len());
```

**Write a `.thm` file** (roundtrip the parsed struct, or build one from scratch):

```rust
use thm_reader::thm::ThmFile;
use binrw::BinWrite;

// `thm` is a ThmFile you parsed or constructed.
thm.write_le(&mut std::fs::File::create("out.thm")?)?;

// or the path convenience:
thm.write_to_path("out.thm")?;
```

`ThmFile` and all of its fields are public, so the same structs used for reading are
used for writing — there is no separate builder model.

## CLI

The `thm-reader` binary is a thin wrapper for quick inspection and JSON dumping.

**Parse a file and print a summary:**

```bash
cargo run --bin thm-reader -- frame.thm
```

```
file:        frame.thm
title:       Head Fixed
polygons:    506 (header reports 506)
materials:   10
boundaries:  7
gases:       2
igu systems: 1
```

**Dump a JSON serialization:**

```bash
cargo run --bin thm-reader -- frame.thm --json frame.json
```

## Testing

```bash
cargo test
```

Integration tests exercise real `.thm` fixtures committed under `test_files/`,
including blank files, geometry with and without cavities/boundary conditions, bad
geometry (parse-must-not-panic), and IGU-bearing files. Format and lint checks can
be run with `cargo fmt --all -- --check` and `cargo clippy --all-targets -- -
D warnings`.

## Coordinate system

Millimetres. Axis orientation matches the THERM 7.x convention (Y increases
upward). Thm Reader does not transform coordinates.

## License

Licensed under the [Mozilla Public License 2.0](LICENSE).
