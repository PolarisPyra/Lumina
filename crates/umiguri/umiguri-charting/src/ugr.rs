//! `.ugr` export: the UMIGURI course rule file written by Tools > Create Course (dialog 500,
//! `FUN_14002ef90`).
//!
//! A course is three tracks played in a row with a shared LIFE gauge. The file is one
//! `KEY\tvalue` line per setting, in a fixed order; `docs/course.md` describes every line.

// Rust guideline compliant 2026-10-09

use std::fmt::Write as _;

use chunithm_charting::model::Difficulty;

/// Number of tracks in a course (the 1st to 3rd track rows of dialog 500).
pub const TRACK_COUNT: usize = 3;

/// Precision of Margrete's stream for real numbers (the C++ default, 6 significant digits).
const REAL_PRECISION: i32 = 6;

/// Smallest decimal exponent written without scientific notation (`%g`).
const MIN_FIXED_EXPONENT: i32 = -4;

/// The course class, the Class combo box (1060).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CourseClass {
    /// Class I (`1`).
    #[default]
    One,
    /// Class II (`2`).
    Two,
    /// Class III (`3`).
    Three,
    /// Class IV (`4`).
    Four,
    /// Class V (`5`).
    Five,
    /// Class ∞ (`INF`).
    Infinite,
    /// Special (`SP`).
    Special,
}

impl CourseClass {
    fn code(self) -> &'static str {
        match self {
            Self::One => "1",
            Self::Two => "2",
            Self::Three => "3",
            Self::Four => "4",
            Self::Five => "5",
            Self::Infinite => "INF",
            Self::Special => "SP",
        }
    }
}

/// The judgments that take LIFE away, the LIFE decrease condition combo box (1068).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DamageCondition {
    /// MISS (`M`).
    #[default]
    Miss,
    /// ATTACK and MISS (`A`).
    Attack,
    /// JUSTICE, ATTACK and MISS (`J`).
    Justice,
}

impl DamageCondition {
    fn code(self) -> &'static str {
        match self {
            Self::Miss => "M",
            Self::Attack => "A",
            Self::Justice => "J",
        }
    }
}

/// The judgments that give LIFE back, the LIFE recovery condition combo box (1071).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HealCondition {
    /// ATTACK, JUSTICE and J-CRITICAL (`A`).
    #[default]
    Attack,
    /// JUSTICE and J-CRITICAL (`J`).
    Justice,
    /// J-CRITICAL (`C`).
    Critical,
}

impl HealCondition {
    fn code(self) -> &'static str {
        match self {
            Self::Attack => "A",
            Self::Justice => "J",
            Self::Critical => "C",
        }
    }
}

/// A chart file and the difficulty it is played at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseChart {
    /// The chart's file, as chosen in the dialog.
    pub path: String,
    /// The difficulty written after the path.
    pub difficulty: Difficulty,
}

/// What one track plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Track {
    /// One chart (`CHART`).
    Chart(CourseChart),
    /// A random song of a level, dialog 581 (`LEVEL`).
    Level(String),
    /// A random one of several charts, dialog 583 (`RANDOM`, one line per chart).
    Random(Vec<CourseChart>),
}

impl Default for Track {
    /// A chart with no file at BASIC, how dialog 500 starts each track (`FUN_14002e5d0`).
    fn default() -> Self {
        Self::Chart(CourseChart { path: String::new(), difficulty: Difficulty::Basic })
    }
}

/// The field wall of the special controls (dialog 584).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FieldWall {
    /// `FIELDWALL INIT`.
    pub initial: f64,
    /// `FIELDWALL FAR`.
    pub far: f64,
    /// `FIELDWALL NEAR`.
    pub near: f64,
    /// `FIELDWALL STEP_S`.
    pub step_s: f64,
    /// `FIELDWALL STEP_F`.
    pub step_f: f64,
}

/// Everything dialog 500 and its special controls (584) write.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Course {
    /// `CRSID`, from [`course_id`].
    pub id: String,
    /// `TITLE`, the course name.
    pub title: String,
    /// `GROUP`.
    pub class: CourseClass,
    /// `LIFE`, the starting LIFE.
    pub life: i32,
    /// `DAMAGE`: which judgments take LIFE away, and how much.
    pub damage: (DamageCondition, i32),
    /// `HEAL`, the LIFE given back after each track.
    pub heal: i32,
    /// `HEALJDG`: how much LIFE a judgment gives back, and which judgments do.
    pub heal_on_judgment: (i32, HealCondition),
    /// The three tracks, in play order (`TRACK 0` to `TRACK 2`).
    pub tracks: [Track; TRACK_COUNT],
    /// `NODUP`: random tracks never pick the same song twice.
    pub no_duplicates: bool,
    /// `REWRITE SPEED`: the forced note speed.
    pub speed: Option<f64>,
    /// `REWRITE FIELDWALL` and its `FIELDWALL` lines.
    pub field_wall: Option<FieldWall>,
    /// `REWRITE SKILL`: the forced skill.
    pub skill: Option<String>,
    /// `HIDERECORD`: random tracks hide the player's records.
    pub hide_record: bool,
}

/// The course ID Margrete makes from a new GUID: `CRS` and the GUID's fields in hexadecimal,
/// the first three lowercase and the last eight bytes uppercase.
///
/// The arguments are the GUID's `Data1` to `Data4`, as `uuid::Uuid::as_fields` returns them.
///
/// # Examples
///
/// ```
/// let id = umiguri_charting::ugr::course_id(0x0123_abcd, 0xef01, 0x2345, &[0xab, 0xcd, 0xef, 1, 2, 3, 4, 5]);
/// assert_eq!(id, "CRS0123abcdef012345ABCDEF0102030405");
/// ```
#[must_use]
pub fn course_id(data1: u32, data2: u16, data3: u16, data4: &[u8; 8]) -> String {
    let mut id = format!("CRS{data1:08x}{data2:04x}{data3:04x}");
    for byte in data4 {
        let _ = write!(id, "{byte:02X}");
    }
    id
}

/// Writes `course` as `.ugr` text.
///
/// Lines end in `\n`; Margrete writes the file in text mode, so on disk they end in `\r\n`
/// (see [`to_file_bytes`]). Real numbers are written as C++ streams write them, with six
/// significant digits.
///
/// # Examples
///
/// ```
/// use umiguri_charting::ugr::{Course, write};
///
/// let text = write(&Course { id: "CRS0".into(), title: "My Course".into(), ..Course::default() });
/// assert!(text.starts_with("VERSION\t2\nCRSID\tCRS0\nGROUP\t1\nTITLE\tMy Course\n"));
/// assert!(text.contains("TRACK\t2\tCHART\t\tBAS\n"));
/// ```
#[must_use]
pub fn write(course: &Course) -> String {
    let mut out = String::new();
    let mut line = |text: String| {
        out.push_str(&text);
        out.push('\n');
    };
    line("VERSION\t2".to_owned());
    line(format!("CRSID\t{}", course.id));
    line(format!("GROUP\t{}", course.class.code()));
    line(format!("TITLE\t{}", course.title));
    line(format!("LIFE\t{}", course.life));
    line(format!("DAMAGE\t{}\t{}", course.damage.0.code(), course.damage.1));
    line(format!("HEAL\t{}", course.heal));
    line(format!("HEALJDG\t{}\t{}", course.heal_on_judgment.0, course.heal_on_judgment.1.code()));
    for (number, track) in course.tracks.iter().enumerate() {
        match track {
            Track::Chart(chart) => line(format!("TRACK\t{number}\tCHART\t{}\t{}", chart.path, difficulty_code(chart.difficulty))),
            Track::Level(level) => line(format!("TRACK\t{number}\tLEVEL\t{level}")),
            Track::Random(charts) => {
                for chart in charts {
                    line(format!("TRACK\t{number}\tRANDOM\t{}\t{}", chart.path, difficulty_code(chart.difficulty)));
                }
            }
        }
    }
    if course.no_duplicates {
        line("NODUP\tTRUE".to_owned());
    }
    if let Some(speed) = course.speed {
        line(format!("REWRITE\tSPEED\t{}", real(speed)));
    }
    if let Some(wall) = &course.field_wall {
        line("REWRITE\tFIELDWALL\tTRUE".to_owned());
        line(format!("FIELDWALL\tINIT\t{}", real(wall.initial)));
        line(format!("FIELDWALL\tFAR\t{}", real(wall.far)));
        line(format!("FIELDWALL\tNEAR\t{}", real(wall.near)));
        line(format!("FIELDWALL\tSTEP_S\t{}", real(wall.step_s)));
        line(format!("FIELDWALL\tSTEP_F\t{}", real(wall.step_f)));
    }
    if let Some(skill) = &course.skill {
        line(format!("REWRITE\tSKILL\t{skill}"));
    }
    if course.hide_record {
        line("HIDERECORD\tTRUE".to_owned());
    }
    out
}

/// The bytes Margrete puts on disk for `text`: UTF-8 without a byte order mark, each `\n`
/// turned into `\r\n` by the text-mode file (`CStdioFile`, flags `0x1001`).
#[must_use]
pub fn to_file_bytes(text: &str) -> Vec<u8> {
    text.replace('\n', "\r\n").into_bytes()
}

/// The difficulty as a track line writes it.
fn difficulty_code(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Basic => "BAS",
        Difficulty::Advanced => "ADV",
        Difficulty::Expert => "EXP",
        Difficulty::Master => "MAS",
        Difficulty::WorldsEnd => "WE",
        Difficulty::Ultima => "ULT",
    }
}

/// `value` as a C++ stream writes a `double` by default, which is `printf("%g")`: six
/// significant digits, fixed notation for exponents from -4 to 5, no trailing zeros.
fn real(value: f64) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    let digits = usize::try_from(REAL_PRECISION - 1).unwrap_or_default();
    let scientific = format!("{value:.digits$e}");
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let exponent: i32 = exponent.parse().unwrap_or_default();
    if (MIN_FIXED_EXPONENT..REAL_PRECISION).contains(&exponent) {
        let decimals = usize::try_from(REAL_PRECISION - 1 - exponent).unwrap_or_default();
        trim_zeros(&format!("{value:.decimals$}")).to_owned()
    } else {
        let sign = if exponent < 0 { '-' } else { '+' };
        format!("{}e{sign}{:02}", trim_zeros(mantissa), exponent.abs())
    }
}

/// `number` without the zeros after its last significant decimal, nor a bare decimal point.
fn trim_zeros(number: &str) -> &str {
    if number.contains('.') { number.trim_end_matches('0').trim_end_matches('.') } else { number }
}

#[cfg(test)]
mod tests {
    use chunithm_charting::model::Difficulty;

    use super::{Course, CourseChart, CourseClass, DamageCondition, FieldWall, HealCondition, Track, real, to_file_bytes, write};

    #[test]
    fn reals_are_written_like_printf_g() {
        assert_eq!(real(1.0), "1");
        assert_eq!(real(-0.1), "-0.1");
        assert_eq!(real(15.0), "15");
        assert_eq!(real(1.234_567), "1.23457");
        assert_eq!(real(123_456.0), "123456");
        assert_eq!(real(1_234_567.0), "1.23457e+06");
        assert_eq!(real(0.0001), "0.0001");
        assert_eq!(real(0.000_012_5), "1.25e-05");
        assert_eq!(real(999_999.5), "1e+06");
    }

    #[test]
    fn every_setting_is_written_in_margrete_order() {
        let chart = |path: &str, difficulty| CourseChart { path: path.into(), difficulty };
        let course = Course {
            id: "CRS0123abcdef012345ABCDEF0102030405".into(),
            title: "コース".into(),
            class: CourseClass::Infinite,
            life: 10,
            damage: (DamageCondition::Justice, 2),
            heal: 1,
            heal_on_judgment: (3, HealCondition::Critical),
            tracks: [
                Track::Chart(chart("a.ugc", Difficulty::WorldsEnd)),
                Track::Level("14+".into()),
                Track::Random(vec![chart("b.ugc", Difficulty::Master), chart("c.ugc", Difficulty::Ultima)]),
            ],
            no_duplicates: true,
            speed: Some(1.5),
            field_wall: Some(FieldWall { initial: 0.0, far: 0.0, near: 15.0, step_s: -0.1, step_f: 0.1 }),
            skill: Some("None".into()),
            hide_record: true,
        };
        let expected = "VERSION\t2\nCRSID\tCRS0123abcdef012345ABCDEF0102030405\nGROUP\tINF\nTITLE\tコース\nLIFE\t10\n\
DAMAGE\tJ\t2\nHEAL\t1\nHEALJDG\t3\tC\nTRACK\t0\tCHART\ta.ugc\tWE\nTRACK\t1\tLEVEL\t14+\n\
TRACK\t2\tRANDOM\tb.ugc\tMAS\nTRACK\t2\tRANDOM\tc.ugc\tULT\nNODUP\tTRUE\nREWRITE\tSPEED\t1.5\n\
REWRITE\tFIELDWALL\tTRUE\nFIELDWALL\tINIT\t0\nFIELDWALL\tFAR\t0\nFIELDWALL\tNEAR\t15\nFIELDWALL\tSTEP_S\t-0.1\n\
FIELDWALL\tSTEP_F\t0.1\nREWRITE\tSKILL\tNone\nHIDERECORD\tTRUE\n";
        assert_eq!(write(&course), expected);
    }

    #[test]
    fn the_file_has_crlf_line_ends_and_no_bom() {
        assert_eq!(to_file_bytes("VERSION\t2\nTITLE\té\n"), b"VERSION\t2\r\nTITLE\t\xc3\xa9\r\n");
    }
}
