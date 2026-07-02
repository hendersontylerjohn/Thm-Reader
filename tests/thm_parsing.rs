mod common;

use thm_reader::thm::types::polygon::Polygon;

// ── Blank file ────────────────────────────────────────────────────────────────

#[test]
fn blank_file_zero_polygons() {
    let result = common::load_thm_raw("File/blank_file.thm");
    assert_eq!(
        result.polygons.len(),
        0,
        "blank file should have zero polygons"
    );
    assert_eq!(
        result.polygons.len(),
        result.header.file_config.num_polygons as usize,
        "polygon count must match header field"
    );
}

#[test]
fn blank_file_library_placeholder_entries() {
    let result = common::load_thm_raw("File/blank_file.thm");
    if !result.library.gases.gases.is_empty() {
        assert_eq!(
            result.library.gases.gases[0].comp_count, -1,
            "empty gas library should have a void placeholder with comp_count == -1"
        );
    }
    if !result.library.materials.is_empty() {
        assert_eq!(
            result.library.materials[0].name.text, "",
            "empty material library should have a blank placeholder"
        );
    }
    if !result.library.bcs.is_empty() {
        assert_eq!(
            result.library.bcs[0].name.text, "",
            "empty BC library should have a blank placeholder"
        );
    }
}

#[test]
fn blank_file_header_title_non_empty() {
    let result = common::load_thm_raw("File/blank_file.thm");
    assert!(
        !result.header.file_info.title.text.is_empty(),
        "header title should not be empty even in a blank file"
    );
}

// ── poly_nocav ────────────────────────────────────────────────────────────────

#[test]
fn poly_nocav_polygon_count_matches_header() {
    let result = common::load_thm_raw("Geometry/poly_nocav.thm");
    assert_eq!(
        result.polygons.len(),
        result.header.file_config.num_polygons as usize,
        "parsed polygon count must match header"
    );
    assert!(
        !result.polygons.is_empty(),
        "poly_nocav should have at least one polygon"
    );
}

#[test]
fn poly_nocav_first_polygon_material_silicone_triangle() {
    use approx::assert_relative_eq;
    let result = common::load_thm_raw("Geometry/poly_nocav.thm");
    match &result.polygons[0] {
        Polygon::Material(m) => {
            assert!(
                m.material_name.text.starts_with("Silicone"),
                "first polygon material should start with 'Silicone', got '{}'",
                m.material_name.text
            );
            assert_eq!(
                m.vertex_count, 3,
                "first polygon should be a triangle (3 vertices)"
            );
            assert_relative_eq!(m.vertices[0].x, 225.3, epsilon = 0.0001);
            assert_relative_eq!(m.vertices[0].y, -248.1, epsilon = 0.0001);
        }
        other => panic!("expected Material polygon at index 0, got {:?}", other),
    }
}

#[test]
fn poly_nocav_all_polygons_are_material() {
    let result = common::load_thm_raw("Geometry/poly_nocav.thm");
    for (i, poly) in result.polygons.iter().enumerate() {
        assert!(
            matches!(poly, Polygon::Material(_)),
            "poly_nocav should contain only Material polygons; index {} is not Material",
            i
        );
    }
}

// ── poly_withcav ──────────────────────────────────────────────────────────────

#[test]
fn poly_withcav_first_is_material_second_is_frame() {
    let result = common::load_thm_raw("Geometry/poly_withcav.thm");
    assert!(!result.polygons.is_empty());
    assert!(
        result.polygons[0].is_material(),
        "first polygon should be Material"
    );
    match &result.polygons[1] {
        Polygon::Material(m) => assert!(
            m.material_name.text.starts_with("Frame"),
            "second polygon should be a Frame material, got '{}'",
            m.material_name.text
        ),
        other => panic!("expected Material at index 1, got {:?}", other),
    }
}

#[test]
fn poly_withcav_sixth_is_boundary_frame_cavity_surface() {
    let result = common::load_thm_raw("Geometry/poly_withcav.thm");
    assert!(
        result.polygons[5].is_boundary(),
        "polygon at index 5 should be Boundary"
    );
    match &result.polygons[5] {
        Polygon::Boundary(b) => assert!(
            b.boundary_name.text.starts_with("Frame Cavity Surface"),
            "boundary name should start with 'Frame Cavity Surface', got '{}'",
            b.boundary_name.text
        ),
        other => panic!("expected Boundary at index 5, got {:?}", other),
    }
}

// ── poly_withcav_withbc ───────────────────────────────────────────────────────

#[test]
fn poly_withcavbc_has_adiabatic_bc_at_index_9() {
    let result = common::load_thm_raw("Geometry/poly_withcav_withbc.thm");
    match &result.polygons[9] {
        Polygon::Boundary(b) => assert!(
            b.boundary_name.text.starts_with("Adiabatic"),
            "polygon 9 should be Adiabatic BC, got '{}'",
            b.boundary_name.text
        ),
        other => panic!("expected Boundary at index 9, got {:?}", other),
    }
}

#[test]
fn poly_withcavbc_has_interior_bc_at_index_12() {
    let result = common::load_thm_raw("Geometry/poly_withcav_withbc.thm");
    match &result.polygons[12] {
        Polygon::Boundary(b) => assert!(
            b.boundary_name.text.starts_with("Interior"),
            "polygon 12 should be Interior BC, got '{}'",
            b.boundary_name.text
        ),
        other => panic!("expected Boundary at index 12, got {:?}", other),
    }
}

// ── Bad geometry files ────────────────────────────────────────────────────────
//
// These files contain structurally problematic geometry. The only invariant we
// assert here is that the binary parse (read_le) completes without panicking.

#[test]
fn bad1_binary_parse_succeeds() {
    let _ = common::load_thm_raw("Geometry/bad1.THM");
}

#[test]
fn bad2_binary_parse_succeeds() {
    let _ = common::load_thm_raw("Geometry/bad2.THM");
}

#[test]
fn bad4_binary_parse_succeeds() {
    let _ = common::load_thm_raw("Geometry/bad4.THM");
}
