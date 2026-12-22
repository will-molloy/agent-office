use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use chrono::{DateTime, Local, Utc};
use clap::Parser;

use agent_office::domain::metadata::ticket::{TicketPattern, TicketUrl};
use agent_office::domain::presence::Thresholds;
use agent_office::run::{self, Art, Config};
use agent_office::scene::holiday::choice::Choice as HolidayChoice;
use agent_office::scene::theme::Theme;
use agent_office::source::discover::{self, Scope};
use agent_office::ui::state::Ui;
use agent_office::ui::theme::{Palette, ThemeChoice};

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// Transcript directory to watch [default: ~/.claude/projects]
    #[arg(long)]
    root: Option<PathBuf>,

    /// Show sessions whose transcript changed within this window, such as 30m, 24h or 7d
    #[arg(long, default_value = "24h", value_parser = parse_duration)]
    window: Duration,

    /// Keep an agent with a question, error or PR ready this long past the window
    #[arg(long, default_value = "7d", value_parser = parse_duration)]
    keep_attention: Duration,

    /// Keep an agent that waits on you (a question or the end of its turn) at its desk this long, then move it to the Idle room. An agent waiting on its own tools, background tasks or subagents is working
    #[arg(long, default_value = "60s", value_parser = parse_duration)]
    idle_after: Duration,

    /// Count a mid-turn agent with nothing running as idle, and flag it stuck?, after this long without a new line
    #[arg(long, default_value = "2m", value_parser = parse_duration)]
    stuck_after: Duration,

    /// Count an agent waiting on its own tool, background task or subagent as idle, and flag it stuck?, after this long without a new line
    #[arg(long, default_value = "15m", value_parser = parse_duration)]
    waiting_stuck_after: Duration,

    /// Send an idle agent home after this long: out of the Idle room, dimmed at the bottom of the table
    #[arg(long, default_value = "1h", value_parser = parse_duration)]
    home_after: Duration,

    /// Regular expression for ticket keys in branch and folder names [default: case-insensitive [A-Z][A-Z0-9]+-\d+]
    #[arg(long, value_parser = TicketPattern::new)]
    ticket_pattern: Option<TicketPattern>,

    /// Ticket link template such as https://tracker.example.com/browse/{key}, opened with enter on a ticket cell
    #[arg(long, env = "AGENT_OFFICE_TICKET_URL", value_parser = TicketUrl::new)]
    ticket_url: Option<TicketUrl>,

    /// Colour palette; auto reads the COLORFGBG hint and falls back to dark. NO_COLOR turns colour off
    #[arg(long, value_enum, default_value_t = ThemeChoice::Auto)]
    theme: ThemeChoice,

    /// Office drawing; auto draws pixel art when the terminal supports Kitty, iTerm2 or Sixel graphics, else ASCII art
    #[arg(long, value_enum, default_value_t = Art::Auto)]
    art: Art,

    /// Look of the pixel art office's rooms
    #[arg(long, value_enum, default_value_t = Theme::Classic)]
    office_theme: Theme,

    /// Holiday decorations for the pixel art office; auto follows the local date
    #[arg(long, value_enum, default_value_t = HolidayChoice::Auto)]
    holiday: HolidayChoice,

    /// Ring the terminal bell once when an agent starts needing you
    #[arg(long)]
    bell: bool,

    /// Turn mouse capture off, so the terminal's own text selection works
    #[arg(long)]
    no_mouse: bool,

    /// Print one frame of the given size, such as 100x40, and exit
    #[arg(long, value_name = "WxH", value_parser = parse_size)]
    snapshot: Option<(u16, u16)>,

    /// Pretend it is always this time (RFC 3339), for reproducible snapshots and screenshots
    #[arg(long, hide = true)]
    now: Option<DateTime<Utc>>,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let Some(root) = args.root.or_else(discover::default_root) else {
        eprintln!("agent-office: cannot find the home directory; pass --root");
        return ExitCode::FAILURE;
    };
    let today = args
        .now
        .unwrap_or_else(Utc::now)
        .with_timezone(&Local)
        .date_naive();
    let config = Config {
        scope: Scope {
            root,
            window: args.window,
            keep_attention: args.keep_attention,
        },
        mouse: !args.no_mouse,
        bell: args.bell,
        art: args.art,
        office_theme: args.office_theme,
        holiday: args.holiday.resolve(today),
        now: args.now,
        ui: Ui {
            thresholds: Thresholds {
                idle_after: args.idle_after,
                stuck_after: args.stuck_after,
                waiting_stuck_after: args.waiting_stuck_after,
                home_after: args.home_after,
            },
            palette: Palette::detect(args.theme),
            ticket_pattern: args.ticket_pattern.unwrap_or_default(),
            ticket_url: args.ticket_url,
            ..Ui::default()
        },
    };
    if let Some(size) = args.snapshot {
        print!("{}", run::snapshot(&config, size));
        return ExitCode::SUCCESS;
    }
    match run::interactive(&config) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("agent-office: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Parses `30s`, `10m`, `2h`, `7d`, or a bare number of minutes.
fn parse_duration(text: &str) -> Result<Duration, String> {
    let text = text.trim();
    let (number, unit) = text.split_at(
        text.find(|c: char| !c.is_ascii_digit())
            .unwrap_or(text.len()),
    );
    let scale = match unit {
        "s" => Some(1),
        "m" | "" => Some(60),
        "h" => Some(3600),
        "d" => Some(86_400),
        _ => None,
    };
    let secs = number
        .parse::<u64>()
        .ok()
        .zip(scale)
        .and_then(|(n, scale)| n.checked_mul(scale));
    secs.map(Duration::from_secs)
        .ok_or_else(|| "expected a duration such as 30s, 10m, 2h or 7d".into())
}

fn parse_size(text: &str) -> Result<(u16, u16), String> {
    let (width, height) = text.split_once('x').unwrap_or_default();
    match (width.parse(), height.parse()) {
        (Ok(width @ 1..), Ok(height @ 1..)) => Ok((width, height)),
        _ => Err("expected a size such as 100x40".into()),
    }
}

#[cfg(test)]
mod tests {
    use clap::error::ErrorKind;

    use super::*;

    #[test]
    fn version_prints_the_package_version() {
        let error = Args::try_parse_from(["agent-office", "--version"])
            .err()
            .unwrap();

        assert_eq!(error.kind(), ErrorKind::DisplayVersion);
        assert_eq!(
            error.to_string(),
            format!("agent-office {}\n", env!("CARGO_PKG_VERSION"))
        );
    }

    #[test]
    fn office_theme_defaults_to_classic_and_reads_a_kebab_case_name() {
        let theme = |args: &[&str]| {
            Args::try_parse_from(["agent-office"].into_iter().chain(args.iter().copied()))
                .map(|a| a.office_theme)
                .ok()
        };

        assert_eq!(theme(&[]), Some(Theme::Classic));
        assert_eq!(theme(&["--office-theme", "classic"]), Some(Theme::Classic));
        assert_eq!(theme(&["--office-theme", "gym"]), None);
    }

    #[test]
    fn holiday_defaults_to_auto_and_reads_a_kebab_case_name() {
        let holiday = |args: &[&str]| {
            Args::try_parse_from(["agent-office"].into_iter().chain(args.iter().copied()))
                .map(|a| a.holiday)
                .ok()
        };

        assert_eq!(holiday(&[]), Some(HolidayChoice::Auto));
        assert_eq!(holiday(&["--holiday", "none"]), Some(HolidayChoice::None));
        assert_eq!(
            holiday(&["--holiday", "new-year"]),
            Some(HolidayChoice::NewYear)
        );
        assert_eq!(holiday(&["--holiday", "arbor-day"]), None);
    }

    #[test]
    fn parse_duration_reads_units_and_bare_minutes() {
        let secs = |text| parse_duration(text).map(|d| d.as_secs()).ok();
        let valid = ["30s", "10m", "2h", "7d", " 5 "].map(secs);
        let invalid = ["5w", "m", "99999999999999999d"].map(secs);

        assert_eq!(valid, [30, 600, 7200, 604_800, 300].map(Some));
        assert_eq!(invalid, [None; 3]);
    }

    #[test]
    fn parse_size_needs_two_positive_numbers() {
        let sizes = ["100x40", "0x40", "100"].map(|s| parse_size(s).ok());

        assert_eq!(sizes, [Some((100, 40)), None, None]);
    }
}
