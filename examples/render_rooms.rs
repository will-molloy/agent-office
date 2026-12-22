//! Renders every room at several tiers, panel sizes and views into PNGs and
//! one labelled contact sheet, through the scene's own drawing code.
//!
//! ```sh
//! cargo run --release --example render_rooms -- <out dir> \
//!     [--theme <name>|all] [--holiday <name>|auto|none|all] [--beat <n>]
//! ```
//!
//! One theme, `classic` unless named, writes into the out dir. `all` writes
//! a folder for each theme. The holiday is `none` unless named, and `all`
//! writes a folder inside each theme's for every holiday.
//!
//! The agents, the clock and the views are fixed, so a run's output is
//! byte-identical to the last run's unless drawing changed.

use std::path::{Path, PathBuf};
use std::time::Duration;

use clap::{Parser, ValueEnum};

use agent_office::domain::room::Room;
use agent_office::scene::anchor::Anchor;
use agent_office::scene::floor::{Floor, Wanted};
use agent_office::scene::holiday::Holiday;
use agent_office::scene::holiday::choice::Choice as HolidayChoice;
use agent_office::scene::render;
use agent_office::scene::theme::Theme;
use agent_office::scene::view::View;
use agent_office::scene::zoom::Zoom;
use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};

/// One way to look at a room.
struct Scenario {
    name: &'static str,
    agents: usize,

    /// The room's picture, in pixels.
    size: (u32, u32),
    view: View,
}

/// The view `levels` half steps in, about the picture's middle.
fn zoomed(levels: u8) -> View {
    let zoom = (0..levels).fold(Zoom::FIT, |zoom, _| zoom.deeper());
    View::FIT.zoomed(zoom, Anchor { x: 500, y: 500 })
}

fn scenarios() -> Vec<Scenario> {
    const PANEL: (u32, u32) = (640, 400);
    let at = |name, agents, size, view| Scenario {
        name,
        agents,
        size,
        view,
    };
    let corner = View::FIT
        .zoomed(Zoom::MAX, Anchor { x: 0, y: 0 })
        .panned(-400, -300);
    vec![
        at("2 agents", 2, PANEL, View::FIT),
        at("4 agents", 4, PANEL, View::FIT),
        at("12 agents", 12, PANEL, View::FIT),
        at("40 agents", 40, PANEL, View::FIT),
        at("12 agents narrow", 12, (360, 480), View::FIT),
        at("4 agents large", 4, (960, 600), View::FIT),
        at("4 agents zoom 2", 4, PANEL, zoomed(2)),
        at("4 agents zoom 4", 4, PANEL, zoomed(4)),
        at("4 agents zoom 4 panned", 4, PANEL, corner),
    ]
}

/// `scenario`'s picture of `room` in `theme`, dressed for `holiday`, with
/// its animated parts on `beat`.
fn render_room(
    room: Room,
    scenario: &Scenario,
    (theme, holiday): (Theme, Option<Holiday>),
    beat: u64,
) -> RgbaImage {
    let ids: Vec<PathBuf> = (0..scenario.agents)
        .map(|i| PathBuf::from(format!("/render/{i:03}.jsonl")))
        .collect();
    let wanted: Vec<Wanted> = ids
        .iter()
        .enumerate()
        .map(|(i, id)| Wanted {
            id,
            room,
            home: false,
            working: i % 3 != 2,
            robot: i % 5 == 4,
            selected: i == 0,
        })
        .collect();
    let mut floor = Floor::new(theme, holiday);
    let sizes = [scenario.size; Room::ALL.len()];
    let frames = floor
        .frame(&wanted, sizes, scenario.view, beat, Duration::ZERO)
        .expect("the panel fits a desk pair");
    let frame = &frames[room.index()];
    let layers = render::layers(frame.layout, frame.fade);
    let glows = (frame.layout.glows.as_slice(), frame.glow_beat);
    render::compose(
        &layers,
        &frame.layout.camera,
        &frame.agents,
        &frame.tables,
        glows,
    )
}

/// A 3 by 5 pixel glyph's rows, three bits each, leftmost bit first.
fn glyph(c: char) -> [u8; 5] {
    match c.to_ascii_uppercase() {
        'A' => [2, 5, 7, 5, 5],
        'B' => [6, 5, 6, 5, 6],
        'C' => [3, 4, 4, 4, 3],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'F' => [7, 4, 6, 4, 4],
        'G' => [3, 4, 5, 5, 3],
        'H' => [5, 5, 7, 5, 5],
        'I' => [7, 2, 2, 2, 7],
        'J' => [1, 1, 1, 5, 2],
        'K' => [5, 5, 6, 5, 5],
        'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5],
        'N' => [6, 5, 5, 5, 5],
        'O' => [2, 5, 5, 5, 2],
        'P' => [6, 5, 6, 4, 4],
        'Q' => [2, 5, 5, 7, 3],
        'R' => [6, 5, 6, 5, 5],
        'S' => [3, 4, 2, 1, 6],
        'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7],
        'V' => [5, 5, 5, 5, 2],
        'W' => [5, 5, 7, 7, 5],
        'X' => [5, 5, 2, 5, 5],
        'Y' => [5, 5, 2, 2, 2],
        'Z' => [7, 1, 2, 4, 7],
        '0' => [7, 5, 5, 5, 7],
        '1' => [2, 6, 2, 2, 7],
        '2' => [6, 1, 2, 4, 7],
        '3' => [6, 1, 2, 1, 6],
        '4' => [5, 5, 7, 1, 1],
        '5' => [7, 4, 6, 1, 6],
        '6' => [3, 4, 7, 5, 7],
        '7' => [7, 1, 2, 2, 2],
        '8' => [7, 5, 7, 5, 7],
        '9' => [7, 5, 7, 1, 6],
        '-' => [0, 0, 7, 0, 0],
        _ => [0; 5],
    }
}

/// Draws `text` with its top-left corner at `(x, y)`, each glyph pixel a
/// `scale` pixel square.
fn label(sheet: &mut RgbaImage, (x, y): (u32, u32), scale: u32, text: &str) {
    for (i, c) in text.chars().enumerate() {
        for (row, bits) in glyph(c).into_iter().enumerate() {
            for col in 0..3 {
                if bits >> (2 - col) & 1 == 1 {
                    let (px, py) = (x + (i as u32 * 4 + col) * scale, y + row as u32 * scale);
                    for (dx, dy) in (0..scale).flat_map(|dx| (0..scale).map(move |dy| (dx, dy))) {
                        sheet.put_pixel(px + dx, py + dy, Rgba([240, 240, 240, 255]));
                    }
                }
            }
        }
    }
}

/// A contact sheet with a row for each room and a column for each scenario.
fn contact_sheet(scenarios: &[Scenario], pictures: &[Vec<RgbaImage>]) -> RgbaImage {
    const CELL: (u32, u32) = (320, 240);
    const GAP: u32 = 8;
    const HEADER: u32 = 36;
    const SIDE: u32 = 80;
    const TEXT: u32 = 2;
    let width = SIDE + scenarios.len() as u32 * (CELL.0 + GAP);
    let height = HEADER + Room::ALL.len() as u32 * (CELL.1 + GAP);
    let mut sheet = RgbaImage::from_pixel(width, height, Rgba([30, 30, 36, 255]));
    for (col, scenario) in scenarios.iter().enumerate() {
        let x = SIDE + col as u32 * (CELL.0 + GAP);
        let (w, h) = scenario.size;
        label(&mut sheet, (x, 6), TEXT, &format!("{w}x{h}"));
        label(&mut sheet, (x, 6 + 7 * TEXT), TEXT, scenario.name);
    }
    for (row, room) in Room::ALL.into_iter().enumerate() {
        let y = HEADER + row as u32 * (CELL.1 + GAP);
        label(&mut sheet, (6, y + 6), TEXT, room.title());
        for (col, picture) in pictures[row].iter().enumerate() {
            let fit = (CELL.0 as f32 / picture.width() as f32)
                .min(CELL.1 as f32 / picture.height() as f32);
            let size = |v: u32| ((v as f32 * fit).round() as u32).max(1);
            let small = imageops::resize(
                picture,
                size(picture.width()),
                size(picture.height()),
                FilterType::Triangle,
            );
            let x = SIDE + col as u32 * (CELL.0 + GAP);
            imageops::replace(&mut sheet, &small, i64::from(x), i64::from(y));
        }
    }
    sheet
}

/// `name` as a file name stem.
fn slug(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

/// Which themes to render.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Choice {
    One(Theme),
    All,
}

impl std::str::FromStr for Choice {
    type Err = String;

    fn from_str(name: &str) -> Result<Choice, String> {
        match name {
            "all" => Ok(Choice::All),
            _ => Theme::from_str(name, true).map(Choice::One),
        }
    }
}

/// Which holidays to render.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holidays {
    One(HolidayChoice),
    All,
}

impl std::str::FromStr for Holidays {
    type Err = String;

    fn from_str(name: &str) -> Result<Holidays, String> {
        match name {
            "all" => Ok(Holidays::All),
            _ => HolidayChoice::from_str(name, true).map(Holidays::One),
        }
    }
}

/// Every holiday the render tool can show, with the name its folder takes.
const HOLIDAYS: [(&str, HolidayChoice); 5] = [
    ("christmas", HolidayChoice::Christmas),
    ("new-year", HolidayChoice::NewYear),
    ("easter", HolidayChoice::Easter),
    ("halloween", HolidayChoice::Halloween),
    ("valentines", HolidayChoice::Valentines),
];

#[derive(Parser)]
struct Args {
    /// Where to write the pictures
    out: PathBuf,

    /// A theme name, or `all`
    #[arg(long, default_value = "classic")]
    theme: Choice,

    /// A holiday name, `auto`, `none` or `all`
    #[arg(long, default_value = "none")]
    holiday: Holidays,

    /// The beat the animated parts are on
    #[arg(long, default_value_t = 0)]
    beat: u64,
}

fn main() {
    let args = Args::parse();
    let scenarios = scenarios();
    let themes: Vec<(Theme, PathBuf)> = match args.theme {
        Choice::One(theme) => vec![(theme, args.out.clone())],
        Choice::All => Theme::ALL
            .into_iter()
            .map(|theme| (theme, args.out.join(theme.name())))
            .collect(),
    };
    let today = chrono::Local::now().date_naive();
    let mut runs = Vec::new();
    for (theme, dir) in themes {
        match args.holiday {
            Holidays::One(choice) => runs.push((theme, choice.resolve(today), dir)),
            Holidays::All => runs.extend(
                HOLIDAYS
                    .into_iter()
                    .map(|(name, choice)| (theme, choice.resolve(today), dir.join(name))),
            ),
        }
    }
    for (theme, holiday, out) in runs {
        std::fs::create_dir_all(&out).expect("create the out dir");
        let mut pictures = Vec::new();
        for room in Room::ALL {
            let mut row = Vec::new();
            for scenario in &scenarios {
                let image = render_room(room, scenario, (theme, holiday), args.beat);
                let name = format!("{}-{}.png", slug(room.title()), slug(scenario.name));
                save(&image, &out.join(name));
                row.push(image);
            }
            pictures.push(row);
        }
        save(
            &contact_sheet(&scenarios, &pictures),
            &out.join("contact-sheet.png"),
        );
        println!(
            "wrote {} pictures to {}",
            Room::ALL.len() * scenarios.len() + 1,
            out.display()
        );
    }
}

fn save(image: &RgbaImage, path: &Path) {
    image.save(path).expect("write the png");
}
