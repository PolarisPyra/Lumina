//! Tests for the `.ugr` export against a course file exported by Margrete itself.

// Rust guideline compliant 2026-10-09

use umiguri_charting::ugr::{self, Course, CourseClass, DamageCondition, FieldWall, HealCondition, Track};

/// Tools > Create Course under Wine: the dialog's defaults, every track a random level 1, no
/// duplicates, every special control on with the speed set to 1.25 (`research/README.md`, "Course
/// export").
const ORIGINAL: &[u8] = include_bytes!("../../../umiguri/test-data/course.ugr");

#[test]
fn the_dialog_defaults_give_the_original_bytes() {
    let level = || Track::Level("1".into());
    let course = Course {
        id: "CRS643bc8e134b445f3A5E0EF3F88BE551D".into(),
        title: "My Course".into(),
        class: CourseClass::One,
        life: 10,
        damage: (DamageCondition::Miss, 1),
        heal: 0,
        heal_on_judgment: (0, HealCondition::Attack),
        tracks: [level(), level(), level()],
        no_duplicates: true,
        speed: Some(1.25),
        field_wall: Some(FieldWall { initial: 0.0, far: 0.0, near: 15.0, step_s: -0.1, step_f: 0.1 }),
        skill: Some("None".into()),
        hide_record: true,
    };
    assert_eq!(ugr::to_file_bytes(&ugr::write(&course)), ORIGINAL);
}
