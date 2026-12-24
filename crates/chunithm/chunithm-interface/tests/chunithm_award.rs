//! Checks the award timings in `AwardTiming` against the shipped SurfRide project.

use std::path::PathBuf;

use chunithm_gameplay::AwardTiming;
use chunithm_surfride::model::SurfRideProject;

#[test]
#[ignore = "requires CHUNITHM_DATA_DIR pointing to a CHUNITHM install"]
fn award_animation_lengths_match_the_game_data() {
    let root = PathBuf::from(std::env::var_os("CHUNITHM_DATA_DIR").expect("CHUNITHM_DATA_DIR"));
    let path = root.join("App/data/surfboard/play/musicInfo/CHU_UI_Playing_00_v10.srd");
    let project = SurfRideProject::parse(&std::fs::read(path).expect("read srd")).expect("parse srd");
    let animation = |layer: &str, name: &str| {
        let (_, layer) = project.find_layer(layer).unwrap_or_else(|| panic!("layer {layer}"));
        layer.animations[layer.animation_index_by_name[name]].clone()
    };
    let clear = |name: &str| animation("L_Playing_clear", name);

    assert_eq!(f64::from(clear("A_fullcombo_action").max_frame()), f64::from(AwardTiming::FULL_COMBO_FRAMES));
    assert_eq!(f64::from(clear("A_perfect_action").max_frame()), f64::from(AwardTiming::ALL_JUSTICE_FRAMES));
    assert_eq!(animation("L_Playing_gauge", "A_game_success").max_frame(), 70.0);
    assert_eq!(animation("L_Playing_gauge", "A_game_failed").max_frame(), 40.0);
}
