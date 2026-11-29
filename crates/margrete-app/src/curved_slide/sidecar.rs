//! The `.mgxc.curves` sidecar file, which keeps Curved SLIDE recipes across sessions.
//!
//! Chart files have no room for Bézier anchors, so saving a chart writes the recipes of its
//! committed Curved SLIDEs next to it as text:
//!
//! ```text
//! margrete-curves 1
//! slide <slide|air> <end|end-no-action> <none|anchors|snap> <interval|-> <sym_h> <sym_v> <widths_linked>
//! anchor <tick> <x> <width> <height> <in lane> <in tick> <out lane> <out tick> <smooth> <width_out> <width_in>
//! copy <mirror> <dt> <dx begin> <dx end>
//! end
//! ```
//!
//! Note ids are not saved, so opening the chart matches each recipe to the note whose shape
//! it samples to exactly; recipes whose notes were changed by another editor are skipped.

// Rust guideline compliant 2026-10-09

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use margrete_model::{LongAttr, Note, NoteKind, ObjectId};

use super::{Anchor, CopyOffset, CurvedSlide, LANES, LinkedCopy, Recipes, SampledPoint, StepMode, offset};

/// The first line of a sidecar file.
const HEADER: &str = "margrete-curves 1";

/// The sidecar file of the chart at `chart`: its path with `.curves` appended.
#[must_use]
pub fn sidecar_path(chart: &Path) -> PathBuf {
    let mut path = chart.as_os_str().to_owned();
    path.push(".curves");
    PathBuf::from(path)
}

impl Recipes {
    /// The sidecar text of every recipe that still matches its notes in `notes`, sorted by
    /// begin tick, or `None` when none does.
    #[must_use]
    pub fn to_sidecar(&self, notes: &[Note]) -> Option<String> {
        let mut slides: Vec<CurvedSlide> =
            self.by_note.keys().filter_map(|&id| self.lift_primary(notes, id, None)).collect();
        if slides.is_empty() {
            return None;
        }
        slides.sort_by_key(|s| (s.begin_tick(), s.anchors[0].x, s.end_tick()));
        let mut text = format!("{HEADER}\n");
        for slide in &slides {
            write_slide(&mut text, slide);
        }
        Some(text)
    }

    /// Reads the sidecar `text` of the chart with `notes`, keeping a recipe for each slide that
    /// samples exactly to one of `notes` at the snap interval `snap`. Returns how many matched.
    ///
    /// # Errors
    ///
    /// Returns the line number and reason when `text` is not a sidecar file.
    pub fn load_sidecar(&mut self, notes: &[Note], text: &str, snap: i32) -> Result<usize, String> {
        let slides = parse(text)?;
        let mut used = HashSet::new();
        let mut matched = 0;
        for mut slide in slides {
            let interval = slide.step_interval.unwrap_or(snap);
            let primary = slide.sample_elements(interval);
            let copies: Vec<_> = slide.copies.iter().map(|c| c.offset.apply(&primary)).collect();
            let mut find = |kind: NoteKind, points: &[SampledPoint]| {
                let note = notes
                    .iter()
                    .find(|n| n.kind == kind && !used.contains(&n.id) && offset(n, points) == Some((0, 0)))?;
                used.insert(note.id);
                Some(note.id)
            };
            let Some(id) = find(slide.kind, &primary) else { continue };
            let copy_ids: Vec<Option<ObjectId>> = copies.iter().map(|points| find(NoteKind::Slide, points)).collect();
            slide.elements = Some(primary.into());
            slide.copy_elements = Some(copies.into());
            slide.last_snap = interval;
            self.record(&slide, id, &copy_ids);
            matched += 1;
        }
        Ok(matched)
    }
}

/// Appends the sidecar block of `slide` to `text`.
fn write_slide(text: &mut String, slide: &CurvedSlide) {
    let kind = if slide.kind == NoteKind::AirSlide { "air" } else { "slide" };
    let end = if slide.end_attr == LongAttr::EndNoAction { "end-no-action" } else { "end" };
    let step = match slide.step_mode {
        StepMode::None => "none",
        StepMode::Anchors => "anchors",
        StepMode::Snap => "snap",
    };
    let interval = slide.step_interval.map_or_else(|| "-".to_owned(), |i| i.to_string());
    let flag = |b: bool| u8::from(b);
    // Writing to a `String` cannot fail.
    let _ = writeln!(
        text,
        "slide {kind} {end} {step} {interval} {} {} {}",
        flag(slide.symmetry_h),
        flag(slide.symmetry_v),
        flag(slide.widths_linked)
    );
    for a in &slide.anchors {
        let _ = writeln!(
            text,
            "anchor {} {} {} {} {} {} {} {} {} {} {}",
            a.tick,
            a.x,
            a.width,
            a.height,
            a.handle_in.0,
            a.handle_in.1,
            a.handle_out.0,
            a.handle_out.1,
            flag(a.smooth),
            a.width_out,
            a.width_in
        );
    }
    for c in &slide.copies {
        let o = c.offset;
        let _ = writeln!(text, "copy {} {} {} {}", flag(o.mirror), o.dt, o.dx.0, o.dx.1);
    }
    text.push_str("end\n");
}

/// The slides of the sidecar `text`.
fn parse(text: &str) -> Result<Vec<CurvedSlide>, String> {
    let mut lines = text.lines().enumerate().map(|(i, l)| (i + 1, l.split_whitespace().collect::<Vec<_>>()));
    match lines.next() {
        Some((_, words)) if words.join(" ") == HEADER => {}
        _ => return Err("line 1: not a margrete-curves 1 file".to_owned()),
    }
    let mut slides = Vec::new();
    let mut current: Option<CurvedSlide> = None;
    for (number, words) in lines {
        let fail = |what: &str| format!("line {number}: {what}");
        match (words.first().copied(), current.as_mut()) {
            (None, _) => {}
            (Some("slide"), None) => current = Some(parse_slide(&words).ok_or_else(|| fail("bad slide"))?),
            (Some("anchor"), Some(slide)) => {
                slide.anchors.push(parse_anchor(&words).ok_or_else(|| fail("bad anchor"))?);
            }
            (Some("copy"), Some(slide)) => slide.copies.push(parse_copy(&words).ok_or_else(|| fail("bad copy"))?),
            (Some("end"), Some(_)) => {
                let slide = current.take().filter(valid).ok_or_else(|| fail("bad anchors"))?;
                slides.push(slide);
            }
            _ => return Err(fail("unexpected line")),
        }
    }
    if current.is_some() {
        return Err("end of file: slide without end".to_owned());
    }
    Ok(slides)
}

/// The word `words[i]` parsed as `T`.
fn field<T: FromStr>(words: &[&str], i: usize) -> Option<T> {
    words.get(i)?.parse().ok()
}

/// The word `words[i]` as a `0` or `1` flag.
fn flag(words: &[&str], i: usize) -> Option<bool> {
    match *words.get(i)? {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

/// The settings of a `slide` line, with no anchors yet.
fn parse_slide(words: &[&str]) -> Option<CurvedSlide> {
    let mut slide = CurvedSlide::new(0);
    slide.anchors.clear();
    slide.kind = match *words.get(1)? {
        "slide" => NoteKind::Slide,
        "air" => NoteKind::AirSlide,
        _ => return None,
    };
    slide.end_attr = match *words.get(2)? {
        "end" => LongAttr::End,
        "end-no-action" => LongAttr::EndNoAction,
        _ => return None,
    };
    slide.step_mode = match *words.get(3)? {
        "none" => StepMode::None,
        "anchors" => StepMode::Anchors,
        "snap" => StepMode::Snap,
        _ => return None,
    };
    slide.step_interval = if *words.get(4)? == "-" { None } else { Some(field(words, 4).filter(|&i: &i32| i > 1)?) };
    slide.symmetry_h = flag(words, 5)?;
    slide.symmetry_v = flag(words, 6)?;
    slide.widths_linked = flag(words, 7)?;
    (words.len() == 8).then_some(slide)
}

/// The anchor of an `anchor` line.
fn parse_anchor(words: &[&str]) -> Option<Anchor> {
    let finite = |i| field::<f32>(words, i).filter(|v| v.is_finite());
    let anchor = Anchor {
        tick: field(words, 1)?,
        x: field(words, 2)?,
        width: field(words, 3)?,
        height: field(words, 4)?,
        handle_in: (finite(5)?, finite(6)?),
        handle_out: (finite(7)?, finite(8)?),
        smooth: flag(words, 9)?,
        width_out: finite(10)?,
        width_in: finite(11)?,
    };
    let fits = (1..=LANES).contains(&anchor.width) && (0..=LANES - anchor.width).contains(&anchor.x);
    (fits && words.len() == 12).then_some(anchor)
}

/// The linked copy of a `copy` line.
fn parse_copy(words: &[&str]) -> Option<LinkedCopy> {
    let offset = CopyOffset { mirror: flag(words, 1)?, dt: field(words, 2)?, dx: (field(words, 3)?, field(words, 4)?) };
    (words.len() == 5).then_some(LinkedCopy { offset, replacing: None })
}

/// Whether `slide` has at least two anchors, all in one tick direction.
fn valid(slide: &CurvedSlide) -> bool {
    let ticks: Vec<i32> = slide.anchors.iter().map(|a| a.tick).collect();
    ticks.len() >= 2 && (ticks.windows(2).all(|w| w[0] < w[1]) || ticks.windows(2).all(|w| w[0] > w[1]))
}

#[cfg(test)]
mod tests {
    use margrete_model::Tick;

    use super::*;
    use crate::curved_slide::CurvedSlides;

    /// The `SLIDE` notes `points` commit to.
    fn slide_note(points: &[SampledPoint]) -> Note {
        let make = |p: &SampledPoint, attr| {
            let mut n = Note::new(NoteKind::Slide, attr, Tick(p.tick), p.x, p.width);
            n.height = p.height;
            n
        };
        let (first, rest) = points.split_first().expect("a begin");
        let (last, rest) = rest.split_last().expect("an end");
        let mut begin = make(first, LongAttr::Begin);
        begin.children.extend(rest.iter().map(|p| make(p, if p.step { LongAttr::Step } else { LongAttr::Control })));
        begin.children.push(make(last, LongAttr::End));
        begin
    }

    #[test]
    fn sidecar_round_trips_recipes_and_copies() {
        let mut slides = CurvedSlides::default();
        let mut slide = CurvedSlide::new(480);
        slide.wave(2);
        slide.anchors[1].width_out = 1.5;
        slide.add_copy();
        slides.push(slide);
        slides.refresh(240);
        let slide = slides.take().remove(0);
        let primary = slide_note(slide.elements());
        let copy = slide_note(&slide.copy_elements()[0]);
        let notes = vec![primary.clone(), copy.clone()];
        let mut recipes = Recipes::default();
        recipes.record(&slide, primary.id, &[Some(copy.id)]);

        let text = recipes.to_sidecar(&notes).expect("one recipe");
        assert!(text.starts_with("margrete-curves 1\nslide slide end none - 0 0 1\nanchor 480 0 4 200 "));

        let mut loaded = Recipes::default();
        assert_eq!(loaded.load_sidecar(&notes, &text, 240), Ok(1));
        let lifted = loaded.lift(&notes, copy.id).expect("lifts through the copy");
        assert_eq!(lifted.anchors, slide.anchors);
        assert_eq!(lifted.copies, vec![LinkedCopy { offset: slide.copies[0].offset, replacing: Some(copy.id) }]);
        assert_eq!(loaded.to_sidecar(&notes), Some(text));
    }

    #[test]
    fn sidecar_skips_changed_notes_and_rejects_bad_files() {
        let mut slides = CurvedSlides::default();
        slides.push(CurvedSlide::new(0));
        slides.refresh(240);
        let slide = slides.take().remove(0);
        let mut note = slide_note(slide.elements());
        let mut recipes = Recipes::default();
        recipes.record(&slide, note.id, &[]);
        let text = recipes.to_sidecar(std::slice::from_ref(&note)).expect("one recipe");
        note.children[0].x += 1;
        assert_eq!(Recipes::default().load_sidecar(std::slice::from_ref(&note), &text, 240), Ok(0));
        assert!(Recipes::default().load_sidecar(&[], "margrete-curves 2\n", 240).is_err());
        assert!(Recipes::default().load_sidecar(&[], &text.replace("end\n", ""), 240).is_err());
        assert_eq!(sidecar_path(Path::new("a/b.mgxc")), PathBuf::from("a/b.mgxc.curves"));
    }
}
