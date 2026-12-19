//! Local score validation without distributing game files.

// Rust guideline compliant 2026-10-09

use margrete_sekai::sus::Score;
use std::fs;

#[test]
#[ignore = "requires SEKAI_SCORES pointing to the local song directories"]
fn native_scores() {
    let mut count = 0;
    for dir in fs::read_dir(std::env::var_os("SEKAI_SCORES").unwrap()).unwrap() {
        for file in fs::read_dir(dir.unwrap().path()).unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_none_or(|x| x != "sus") {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap();
            // The asset pack also stores bare song identifiers as TextAssets.
            if path.file_stem().and_then(|s| s.to_str()) == Some(text.as_str()) {
                assert!(Score::parse(text).is_err());
                continue;
            }
            let mut score =
                Score::parse(text.clone()).unwrap_or_else(|e| panic!("{} {e}", path.display()));
            margrete_sekai::sus::Clock::read(&score)
                .unwrap_or_else(|e| panic!("{} {e}", path.display()));
            let token = score.rows().next().unwrap().1[..2].to_owned();
            score
                .replace(0, 0, if token == "00" { "01" } else { "00" })
                .unwrap();
            assert_ne!(score.source(), text);
            score.replace(0, 0, &token).unwrap();
            assert_eq!(score.source(), text);
            count += 1;
        }
    }
    assert!(count > 0);
    eprintln!("Validated {count} scores");
}
