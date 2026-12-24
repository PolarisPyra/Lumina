//! Renders `samples/sample.mgxc` and compares it with the original's output under Wine.

use std::path::Path;

use lumina_chart_image::{NoteIcons, Options, render};

fn workspace() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../.."))
}

fn draw(options: Options) -> lumina_chart_image::ChartImage {
    let root = workspace();
    let chart = umiguri_charting::mgxc::read(&std::fs::read(root.join("samples/sample.mgxc")).unwrap()).unwrap();
    let icons = NoteIcons::built_in().unwrap();
    let font = std::fs::read(root.join("crates/lumina/assets/fonts/Inter-Regular.ttf")).unwrap();
    render(&chart, options, &icons, &font).unwrap()
}

#[test]
fn sizes_match_the_original() {
    let plain = draw(Options::default());
    assert_eq!((plain.width(), plain.height()), (288, 1048));
    let wide = draw(Options { extended_field: true, ..Options::default() });
    assert_eq!((wide.width(), wide.height()), (672, 1048));
    let info = draw(Options { music_info: true, ..Options::default() });
    assert_eq!((info.width(), info.height()), (288, 1176));
}

/// Writes the renders next to the references when `CHART_IMAGE_DUMP` is set.
#[test]
fn dump_for_comparison() {
    let Some(directory) = std::env::var_os("CHART_IMAGE_DUMP") else { return };
    let directory = Path::new(&directory);
    for (name, options) in [
        ("plain", Options::default()),
        ("wide", Options { extended_field: true, ..Options::default() }),
        ("info", Options { music_info: true, ..Options::default() }),
    ] {
        std::fs::write(directory.join(format!("port-{name}.png")), draw(options).to_png().unwrap()).unwrap();
    }
}

/// Every bar, beat and lane line pixel of the original's image is in the port's, except where
/// an anti-aliased body edge covers it: Wine's GDI+ does not anti-alias, the port does.
#[test]
fn lines_match_the_original() {
    for (name, options) in
        [("plain", Options::default()), ("wide", Options { extended_field: true, ..Options::default() })]
    {
        let reference =
            tiny_skia::Pixmap::load_png(workspace().join(format!("research/wine/shots/convert-{name}.png"))).unwrap();
        let port = draw(options).to_rgba();
        let (mut lines, mut covered) = (0, 0);
        for (i, pixel) in reference.pixels().iter().enumerate() {
            let rgba = [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()];
            if rgba == [0x40, 0x40, 0x40, 0xff] || rgba == [0x80, 0x80, 0x80, 0xff] {
                lines += 1;
                if port[i * 4..i * 4 + 4] != rgba {
                    covered += 1;
                }
            }
        }
        // The sample has 28 such pixels in each image.
        assert!(lines > 6000 && covered <= 28, "{name}: {covered} of {lines} line pixels differ");
    }
}
