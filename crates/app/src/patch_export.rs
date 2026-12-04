//! Patch list as a PDF: which fixture, which mode, which universe and
//! address – to hang at the desk or hand to the rigging crew.
//!
//! * [`prepare`] turns the show into rows grouped by universe (pure, no
//!   translated text, no I/O),
//! * `layout` draws them on A4 in one of two [`Variant`]s, on top of the
//!   small canvas in `pdf`,
//! * [`Pending`] is the save dialog started from the File menu.

mod layout;
mod pdf;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

use dmxcraft_core::{Show, UNIVERSE_SIZE};
use eframe::egui;

use crate::i18n::t;

/// How the sheet looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// Sheet with show name, summary and one table per universe.
    Designed,
    /// Only a compact black-on-white table.
    Plain,
}

/// Everything a patch sheet shows.
#[derive(Clone, Debug, PartialEq)]
pub struct PatchSheet {
    pub show_name: String,
    /// Universes that have fixtures, in ascending order.
    pub universes: Vec<UniverseTable>,
    /// Number of fixtures in all universes.
    pub fixtures: usize,
    /// Number of occupied addresses in all universes.
    pub channels: usize,
    /// Whether any fixture is in a group (otherwise the column is left out).
    pub has_groups: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UniverseTable {
    /// Number as shown in the interface (1-based).
    pub number: u16,
    /// Occupied addresses of the universe.
    pub channels: usize,
    /// Fixtures by ascending start address.
    pub rows: Vec<PatchRow>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PatchRow {
    /// Running number over the whole sheet (by universe and address).
    pub number: usize,
    pub name: String,
    /// Manufacturer and model.
    pub fixture: String,
    pub mode: String,
    pub channels: u16,
    /// Address range, e.g. `1.001 – 1.016`.
    pub address: String,
    /// Names of the groups the fixture is in, comma-separated.
    pub groups: String,
}

/// Rows of the patch list, grouped by universe and sorted by address.
/// `show_name` is the name shown in the title bar (the file name).
pub fn prepare(show: &Show, show_name: &str) -> PatchSheet {
    let mut order: Vec<_> = show.fixtures.iter().collect();
    order.sort_by_key(|f| (f.universe, f.address, f.id.0));
    let mut universes: Vec<UniverseTable> = Vec::new();
    let mut has_groups = false;
    for (i, f) in order.into_iter().enumerate() {
        let ty = show.type_of(f);
        let channels = ty.map_or(0, |t| t.channel_count());
        let groups = show
            .groups
            .iter()
            .filter(|g| g.fixtures.contains(&f.id))
            .map(|g| g.name.trim())
            .filter(|n| !n.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        has_groups |= !groups.is_empty();
        let number = u16::from(f.universe) + 1;
        if universes.last().is_none_or(|u| u.number != number) {
            let used = show.address_map(f.universe);
            universes.push(UniverseTable {
                number,
                channels: used.iter().filter(|s| s.is_some()).count(),
                rows: Vec::new(),
            });
        }
        let row = PatchRow {
            number: i + 1,
            name: f.name.clone(),
            // unknown type (library entry missing): at least show its key
            fixture: ty.map_or_else(
                || f.type_key.clone(),
                // no manufacturer: no stray space
                |t| {
                    format!("{} {}", t.manufacturer.trim(), t.model.trim())
                        .trim()
                        .to_string()
                },
            ),
            mode: ty.map_or_else(String::new, |t| t.mode.clone()),
            channels,
            address: format_address(f.universe, f.address, channels),
            groups,
        };
        if let Some(u) = universes.last_mut() {
            u.rows.push(row);
        }
    }
    PatchSheet {
        show_name: show_name.to_string(),
        fixtures: universes.iter().map(|u| u.rows.len()).sum(),
        channels: universes.iter().map(|u| u.channels).sum(),
        universes,
        has_groups,
    }
}

/// Address range as `universe.address`, three digits: `1.001 – 1.016`
/// (universe 0-based as in the show, shown 1-based). One channel (or an
/// unknown channel count) gives only the start address.
pub fn format_address(universe: u8, address: u16, channels: u16) -> String {
    let u = u16::from(universe) + 1;
    let last = address
        .saturating_add(channels.saturating_sub(1))
        .min(UNIVERSE_SIZE as u16);
    if last > address {
        format!("{u}.{address:03} – {u}.{last:03}")
    } else {
        format!("{u}.{address:03}")
    }
}

/// The sheet as PDF file content. `date` is printed as given.
pub fn render(sheet: &PatchSheet, variant: Variant, date: &str) -> Result<Vec<u8>, String> {
    layout::render(sheet, variant, date)
}

/// Writes the patch list of a show to `path`.
pub fn export(show: &Show, show_name: &str, variant: Variant, path: &Path) -> Result<(), String> {
    let sheet = prepare(show, show_name);
    let bytes = render(&sheet, variant, &crate::profiles::today())?;
    std::fs::write(path, bytes).map_err(|e| e.to_string())
}

/// Running “save as” dialog for the export (own thread, like the other
/// system dialogs).
pub struct Pending {
    variant: Variant,
    rx: Receiver<Option<PathBuf>>,
}

impl Pending {
    /// Opens the dialog. `show_path` is the current show file (start folder),
    /// `show_name` the name for the suggested file name.
    pub fn start(variant: Variant, show_path: &str, show_name: &str, ctx: &egui::Context) -> Self {
        let (tx, rx) = channel();
        let dir = PathBuf::from(show_path)
            .parent()
            .filter(|d| d.is_dir())
            .map(Path::to_path_buf);
        let name = file_name(&tr!("{name} – patch list", name = show_name));
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let mut dialog = rfd::FileDialog::new()
                .set_title(t("Export patch list"))
                .add_filter(t("PDF document"), &["pdf"])
                .set_file_name(name);
            if let Some(dir) = dir {
                dialog = dialog.set_directory(dir);
            }
            let _ = tx.send(dialog.save_file().map(with_pdf_extension));
            ctx.request_repaint();
        });
        Self { variant, rx }
    }

    /// `Some` once the dialog has been closed (inner `None` = cancelled).
    pub fn poll(&self) -> Option<(Variant, Option<PathBuf>)> {
        self.rx.try_recv().ok().map(|r| (self.variant, r))
    }
}

/// Suggested file name: the title without characters file systems reject.
fn file_name(title: &str) -> String {
    let clean: String = title
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    format!("{}.pdf", clean.trim())
}

fn with_pdf_extension(p: PathBuf) -> PathBuf {
    if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf")) {
        p
    } else {
        // append instead of replacing: “Show v1.2” must not become “Show v1.pdf”
        let mut name = p.into_os_string();
        name.push(".pdf");
        PathBuf::from(name)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use dmxcraft_core::{ChannelDef, ChannelKind, FixtureType};

    fn fixture_type(
        key: &str,
        manufacturer: &str,
        model: &str,
        mode: &str,
        n: usize,
    ) -> FixtureType {
        FixtureType {
            key: key.into(),
            manufacturer: manufacturer.into(),
            model: model.into(),
            mode: mode.into(),
            channels: (0..n)
                .map(|i| ChannelDef::new(format!("Ch {}", i + 1), ChannelKind::Dimmer))
                .collect(),
            physical: None,
            heads: None,
        }
    }

    /// 142 fixtures in two universes (several pages in both variants), with
    /// umlauts, other scripts and a name that is too long for its column.
    pub(crate) fn sample_show() -> Show {
        let mut show = Show::new("Sample", 2);
        show.upsert_fixture_type(fixture_type("par", "Generic", "RGBW PAR", "8 channels", 8));
        show.upsert_fixture_type(fixture_type(
            "spot",
            "Müller Lichttechnik",
            "Bühnenscheinwerfer Größe XL Profile 350",
            "Extended 16-bit",
            16,
        ));
        show.upsert_fixture_type(fixture_type(
            "bar",
            "Lumière",
            "Barre LED 12",
            "12 Kanäle",
            12,
        ));
        show.upsert_fixture_type(fixture_type("dim", "Generic", "Dimmer", "1 channel", 1));
        let mut add = |name: String, key: &str, universe: u8, address: u16| {
            show.add_fixture(name, key, universe, address).unwrap()
        };
        // universe 1: 48 PARs, 40 dimmers
        let mut front = Vec::new();
        for i in 0..48u16 {
            let name = match i {
                0 => "PAR Bühne links".to_string(),
                1 => "PAR Bühne rechts außen".to_string(),
                2 => "Café Żółć – Ελληνικά – Привет".to_string(),
                3 => "A fixture name that is far too long to fit into its column".to_string(),
                4 => "Check ✓ → Stern ★".to_string(),
                _ => format!("PAR {}", i + 1),
            };
            let id = add(name, "par", 0, 1 + i * 8);
            if i < 12 {
                front.push(id);
            }
        }
        for i in 0..40u16 {
            add(format!("Saallicht {}", i + 1), "dim", 0, 400 + i);
        }
        // universe 2: 16 spots, 8 LED bars, 30 dimmers
        let spots: Vec<_> = (0..16u16)
            .map(|i| add(format!("Spot Übergang {}", i + 1), "spot", 1, 1 + i * 16))
            .collect();
        let bars: Vec<_> = (0..8u16)
            .map(|i| add(format!("Bar {}", i + 1), "bar", 1, 257 + i * 12))
            .collect();
        for i in 0..30u16 {
            add(format!("Arbeitslicht {}", i + 1), "dim", 1, 400 + i);
        }
        show.add_group("Front", front.clone());
        show.add_group("Spots hinten", spots);
        show.add_group("Wärme", front.into_iter().take(4).collect());
        show.add_group("Horizont", bars);
        show
    }

    #[test]
    fn address_ranges() {
        assert_eq!(format_address(0, 1, 16), "1.001 – 1.016");
        assert_eq!(format_address(1, 497, 16), "2.497 – 2.512");
        assert_eq!(format_address(0, 5, 1), "1.005");
        // unknown fixture type: no channels known
        assert_eq!(format_address(2, 5, 0), "3.005");
        // never beyond the universe
        assert_eq!(format_address(0, 510, 8), "1.510 – 1.512");
    }

    #[test]
    fn rows_grouped_by_universe_and_sorted_by_address() {
        let mut show = Show::new("S", 2);
        show.upsert_fixture_type(fixture_type("par", "Generic", "PAR", "8ch", 8));
        show.upsert_fixture_type(fixture_type("dim", " ", "Dimmer", "1ch", 1));
        // patched out of order, universe 3 before universe 1
        let c = show.add_fixture("C", "dim", 2, 100).unwrap();
        let b = show.add_fixture("B", "par", 0, 17).unwrap();
        let a = show.add_fixture("A", "par", 0, 1).unwrap();
        show.add_group("Front", vec![a, b]);
        show.add_group("All", vec![a, b, c]);
        show.add_group("Empty", vec![]);

        let sheet = prepare(&show, "My show");
        assert_eq!(sheet.show_name, "My show");
        assert_eq!(sheet.fixtures, 3);
        assert_eq!(sheet.channels, 17);
        assert!(sheet.has_groups);
        // only universes that are used
        let numbers: Vec<u16> = sheet.universes.iter().map(|u| u.number).collect();
        assert_eq!(numbers, [1, 3]);
        let u1 = &sheet.universes[0];
        assert_eq!(u1.channels, 16);
        let names: Vec<&str> = u1.rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["A", "B"]);
        assert_eq!(u1.rows[0].number, 1);
        assert_eq!(u1.rows[0].fixture, "Generic PAR");
        assert_eq!(u1.rows[0].mode, "8ch");
        assert_eq!(u1.rows[0].channels, 8);
        assert_eq!(u1.rows[0].address, "1.001 – 1.008");
        assert_eq!(u1.rows[0].groups, "Front, All");
        assert_eq!(u1.rows[1].address, "1.017 – 1.024");
        let u3 = &sheet.universes[1];
        assert_eq!(u3.channels, 1);
        assert_eq!(u3.rows[0].number, 3);
        // no manufacturer: no stray space
        assert_eq!(u3.rows[0].fixture, "Dimmer");
        assert_eq!(u3.rows[0].address, "3.100");
        assert_eq!(u3.rows[0].groups, "All");
    }

    #[test]
    fn empty_show_and_missing_type() {
        let sheet = prepare(&Show::new("S", 2), "S");
        assert!(sheet.universes.is_empty());
        assert_eq!((sheet.fixtures, sheet.channels), (0, 0));
        assert!(!sheet.has_groups);

        // a fixture whose type is gone still gets a row
        let mut show = Show::new("S", 2);
        show.upsert_fixture_type(fixture_type("par", "Generic", "PAR", "8ch", 8));
        show.add_fixture("A", "par", 0, 1).unwrap();
        show.fixture_types.clear();
        let sheet = prepare(&show, "S");
        let row = &sheet.universes[0].rows[0];
        assert_eq!(row.fixture, "par");
        assert_eq!((row.channels, row.address.as_str()), (0, "1.001"));
        assert!(!sheet.has_groups);
    }

    #[test]
    fn sample_summary() {
        let sheet = prepare(&sample_show(), "Sample");
        assert_eq!(sheet.fixtures, 142);
        assert_eq!(sheet.universes.len(), 2);
        assert_eq!(sheet.universes[0].rows.len(), 88);
        assert_eq!(sheet.universes[0].channels, 48 * 8 + 40);
        assert_eq!(sheet.universes[1].rows.len(), 54);
        assert_eq!(sheet.universes[1].channels, 16 * 16 + 8 * 12 + 30);
        assert_eq!(sheet.channels, 424 + 382);
    }

    #[test]
    fn file_names() {
        assert_eq!(
            file_name("Tour 24/25: A – patch list"),
            "Tour 24_25_ A – patch list.pdf"
        );
        assert_eq!(
            with_pdf_extension("a/Show v1.2".into()),
            PathBuf::from("a/Show v1.2.pdf")
        );
        assert_eq!(
            with_pdf_extension("a/b.PDF".into()),
            PathBuf::from("a/b.PDF")
        );
    }
}
