mod common;

#[test]
#[ignore = "run manually: `cargo test --test thm_igu -- --ignored discover_igu_fixtures --nocapture`"]
fn discover_igu_fixtures() {
    let files = [
        "AluminumSlider/HF_01.THM",
        "AluminumSlider/HV_01.THM",
        "AluminumSlider/JF_01.THM",
        "AluminumSlider/JV_01.THM",
        "AluminumSlider/MR_01.THM",
        "AluminumSlider/SF_01.THM",
        "AluminumSlider/SV_01.THM",
    ];
    for path in &files {
        let raw = common::load_thm_raw(path);
        let has_igu = raw.igus.is_some();
        let count = raw.igus.as_ref().map(|v| v.len()).unwrap_or(0);
        println!("{}: has_igu={} count={}", path, has_igu, count);
        if let Some(igus) = &raw.igus {
            for igu in igus {
                println!(
                    "  '{}' num_lites={} uval_winter={:.4}",
                    igu.name.text, igu.num_lites, igu.uval_winter
                );
            }
        }
    }
}

#[test]
fn igu_present_in_hf_01() {
    let raw = common::load_thm_raw("AluminumSlider/HF_01.THM");
    assert!(
        raw.igus.is_some(),
        "HF_01.THM should contain IGU data. If it does not, run the \
         discover_igu_fixtures test to find the correct fixture and update \
         the fixture path in all tests in this file."
    );
}

#[test]
fn igu_pane_count_matches_num_lites() {
    let raw = common::load_thm_raw("AluminumSlider/HF_01.THM");
    let igus = raw.igus.expect("HF_01.THM must contain IGU data");
    for igu in &igus {
        assert_eq!(
            igu.panes.len(),
            igu.num_lites as usize,
            "pane count {} should equal num_lites {} in IGU '{}'",
            igu.panes.len(),
            igu.num_lites,
            igu.name.text
        );
    }
}

#[test]
fn igu_gap_count_is_num_lites_minus_one() {
    let raw = common::load_thm_raw("AluminumSlider/HF_01.THM");
    let igus = raw.igus.expect("HF_01.THM must contain IGU data");
    for igu in &igus {
        if igu.num_lites > 1 {
            assert_eq!(
                igu.gaps.len(),
                (igu.num_lites - 1) as usize,
                "gap count {} should be num_lites-1={} in IGU '{}'",
                igu.gaps.len(),
                igu.num_lites - 1,
                igu.name.text
            );
        }
    }
}

#[test]
fn igu_uval_winter_in_physical_bounds() {
    let raw = common::load_thm_raw("AluminumSlider/HF_01.THM");
    let igus = raw.igus.expect("HF_01.THM must contain IGU data");
    for igu in &igus {
        assert!(
            igu.uval_winter > 0.0 && igu.uval_winter < 10.0,
            "uval_winter {:.4} is outside physical bounds (0, 10) W/m²K for IGU '{}'",
            igu.uval_winter,
            igu.name.text
        );
    }
}

#[test]
fn igu_gas_mixture_ratios_sum_to_one() {
    let raw = common::load_thm_raw("AluminumSlider/HF_01.THM");
    let igus = raw.igus.expect("HF_01.THM must contain IGU data");
    for igu in &igus {
        for (i, gas_mix) in igu.gas_mixtures.iter().enumerate() {
            if !gas_mix.gases.is_empty() {
                let ratio_sum: f32 = gas_mix.gases.iter().map(|g| g.ratio).sum();
                assert!(
                    (ratio_sum - 1.0).abs() < 0.01,
                    "gas mixture {} in IGU '{}': ratios sum to {:.4}, expected ~1.0",
                    i,
                    igu.name.text,
                    ratio_sum
                );
            }
        }
    }
    let has_nonempty_mix = igus
        .iter()
        .any(|igu| igu.gas_mixtures.iter().any(|gm| !gm.gases.is_empty()));
    assert!(
        has_nonempty_mix,
        "HF_01.THM should have at least one IGU with non-empty gas mixtures to test ratio sums"
    );
}
