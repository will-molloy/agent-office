//! The app around the UI: the terminal, signals, input and the main loop, or
//! one frame printed as text.

use std::collections::HashSet;
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant, SystemTime};

use chrono::{DateTime, Utc};
use ratatui::DefaultTerminal;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event};
use ratatui::crossterm::execute;
use ratatui::layout::Rect;

use crate::domain::agent::Agent;
use crate::domain::attention::Reason;
use crate::open_url;
use crate::source::discover::{Scan, Scope};
use crate::source::thread::{self, Rescan};
use crate::source::watch::Watch;
use crate::text;
use crate::ui::frame;
use crate::ui::input::{Hits, message};
use crate::ui::rows::Row;
use crate::ui::state::{Effect, Hint, Ui};
use crate::ui::update::update;

/// How often ages and statuses are redrawn while there are agents.
const REDRAW_EVERY: Duration = Duration::from_secs(2);

/// How long the main loop gets to restore the terminal after a stop signal.
const STOP_GRACE: Duration = Duration::from_secs(1);

pub struct Config {
    pub scope: Scope,

    pub mouse: bool,

    /// Ring the terminal bell when an agent starts needing the person.
    pub bell: bool,

    /// The UI to start with, which carries the thresholds and palette.
    pub ui: Ui,
}

/// One frame `width` by `height` as text, with transcripts found at the real
/// time and agents placed at `now`.
pub fn snapshot(config: &Config, (width, height): (u16, u16), now: DateTime<Utc>) -> String {
    let mut watch = Watch::new(config.scope.clone(), config.ui.thresholds);
    watch.rescan(SystemTime::now(), Scan::Full);
    let agents = watch.agents();
    let mut ui = config.ui.clone();
    let rows = ui.rows(&agents, now);
    ui.reconcile(&rows);
    let mut buf = Buffer::empty(Rect::new(0, 0, width, height));
    frame::draw(&rows, &ui, now, &mut buf);
    frame_text(&buf)
}

/// The text of a drawn frame, one line per row with trailing spaces trimmed.
pub fn frame_text(buf: &Buffer) -> String {
    let mut text = String::new();
    for row in buf.content.chunks(usize::from(buf.area.width)) {
        let mut line = String::new();
        let mut skip = 0;
        for cell in row {
            if skip > 0 {
                skip -= 1;
                continue;
            }
            skip = text::width(cell.symbol()).saturating_sub(1);
            line.push_str(cell.symbol());
        }
        text.push_str(line.trim_end());
        text.push('\n');
    }
    text
}

/// What wakes the main loop.
enum Wake {
    /// A key, click or resize, or the error that ended reading them.
    Input(io::Result<Event>),

    /// The watch thread's latest agents.
    Agents(Arc<[Agent]>),

    /// The process was asked to stop.
    Stop,
}

/// Runs the app in the terminal until the person quits or a signal stops it.
pub fn interactive(config: &Config) -> io::Result<()> {
    let (wake, woken) = mpsc::channel();
    stop_on_signals(wake.clone())?;
    let agents = wake.clone();
    let watch = Watch::new(config.scope.clone(), config.ui.thresholds);
    let rescan = thread::spawn(watch, move |a| agents.send(Wake::Agents(a)).is_ok());
    ratatui::run(|terminal| {
        let _mouse = config.mouse.then(MouseCapture::start).flatten();
        read_input(wake);
        run(terminal, config, &rescan, &woken)
    })
}

/// Draws when something changed, and every `REDRAW_EVERY` while there are
/// agents, so ages stay current. Otherwise it sleeps until woken. With
/// `--bell`, a drawn frame rings once when it shows attention the last drawn
/// frame didn't, so the first frame rings for attention already there.
fn run(
    terminal: &mut DefaultTerminal,
    config: &Config,
    rescan: &Rescan,
    woken: &Receiver<Wake>,
) -> io::Result<()> {
    let mut agents: Arc<[Agent]> = Arc::new([]);
    let mut ui = config.ui.clone();
    let mut hits = Hits::default();
    let mut dirty = true;
    let mut last_tick = Instant::now();
    let mut shown_attention = HashSet::new();
    loop {
        if last_tick.elapsed() >= REDRAW_EVERY {
            last_tick = Instant::now();
            dirty |= !agents.is_empty();
        }
        let now = Utc::now();
        let rows = ui.rows(&agents, now);
        ui.reconcile(&rows);
        if dirty {
            terminal.draw(|f| hits = frame::draw(&rows, &ui, now, f.buffer_mut()))?;
            dirty = false;
            if config.bell {
                let attention_of =
                    |r: &Row| Some((r.agent.id.clone(), r.presence.attention()?.reason));
                let attention: HashSet<(PathBuf, Reason)> =
                    rows.iter().filter_map(attention_of).collect();
                if !attention.is_subset(&shown_attention) {
                    io::stdout().write_all(b"\x07")?;
                    io::stdout().flush()?;
                }
                shown_attention = attention;
            }
        }
        let event = match woken.recv_timeout(REDRAW_EVERY.saturating_sub(last_tick.elapsed())) {
            Ok(Wake::Input(event)) => event?,
            Ok(Wake::Agents(latest)) => {
                agents = latest;
                dirty = true;
                continue;
            }
            Err(RecvTimeoutError::Timeout) => continue,
            Ok(Wake::Stop) | Err(RecvTimeoutError::Disconnected) => return Ok(()),
        };
        if let Event::Resize(..) = event {
            dirty = true;
        } else if let Some(msg) = message(&event, &hits) {
            dirty = true;
            match update(&mut ui, msg, &rows) {
                Some(Effect::Quit) => return Ok(()),
                Some(Effect::Rescan) => rescan.request(),
                Some(Effect::Open(url)) if open_url::open(&url).is_err() => {
                    ui.hint = Some(Hint::CouldNotOpen);
                }
                Some(Effect::Open(_)) | None => {}
            }
        }
    }
}

/// Mouse capture, turned off when dropped or on a panic.
struct MouseCapture;

impl MouseCapture {
    /// `None` when the terminal refuses it.
    fn start() -> Option<MouseCapture> {
        execute!(io::stdout(), EnableMouseCapture).ok()?;
        let restore = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let _ = execute!(io::stdout(), DisableMouseCapture);
            restore(info);
        }));
        Some(MouseCapture)
    }
}

impl Drop for MouseCapture {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), DisableMouseCapture);
    }
}

/// Reads keys, clicks and resizes on a thread of its own, so the main loop
/// can wait for input and new agents at once.
fn read_input(wake: Sender<Wake>) {
    std::thread::spawn(move || {
        loop {
            let event = event::read();
            let failed = event.is_err();
            if wake.send(Wake::Input(event)).is_err() || failed {
                return;
            }
        }
    });
}

/// Wakes the main loop to stop when the process is asked to, so the terminal
/// is restored on the way out. Exits the process if it is still running
/// `STOP_GRACE` later: when the terminal closes, crossterm's event reader can
/// spin on the closed tty, and nothing is left to restore.
fn stop_on_signals(wake: Sender<Wake>) -> io::Result<()> {
    let stopped = move || {
        let _ = wake.send(Wake::Stop);
        std::thread::sleep(STOP_GRACE);
        std::process::exit(1);
    };

    #[cfg(unix)]
    {
        use signal_hook::consts::{SIGHUP, SIGINT, SIGQUIT, SIGTERM};

        let mut signals = signal_hook::iterator::Signals::new([SIGINT, SIGTERM, SIGHUP, SIGQUIT])?;
        std::thread::spawn(move || {
            if signals.forever().next().is_some() {
                stopped();
            }
        });
    }

    // Windows has no blocking signal iterator, so a thread checks a flag instead.
    #[cfg(not(unix))]
    {
        use signal_hook::consts::{SIGINT, SIGTERM};
        use std::sync::atomic::{AtomicBool, Ordering};

        let raised = Arc::new(AtomicBool::new(false));
        for signal in [SIGINT, SIGTERM] {
            signal_hook::flag::register(signal, Arc::clone(&raised))?;
        }
        std::thread::spawn(move || {
            while !raised.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(250));
            }
            stopped();
        });
    }
    Ok(())
}
