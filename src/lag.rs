//! Lag and freezes, for the log: slow UI frames with where their time went, and a watchdog for a
//! frame that doesn't end.

use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// A frame slower than this is logged, with its phases.
const SLOW: Duration = Duration::from_millis(50);
/// The watchdog logs a frame still running after this, then after twice as long, and so on.
const STUCK: Duration = Duration::from_secs(1);
/// At most one slow-frame line per this; the rest are counted.
const EVERY: Duration = Duration::from_secs(1);

struct State {
    frame: u64,
    start: Option<Instant>,
    phase: &'static str,
    /// Each phase and when it ended.
    marks: Vec<(&'static str, Instant)>,
    slow_logged: Option<Instant>,
    slow_unlogged: u32,
}

static STATE: Mutex<State> = Mutex::new(State { frame: 0, start: None, phase: "", marks: Vec::new(), slow_logged: None, slow_unlogged: 0 });

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// At the start of each frame.
pub fn frame_start() {
    let mut s = state();
    s.frame += 1;
    (s.start, s.phase) = (Some(Instant::now()), "start");
    s.marks.clear();
}

/// Marks where the frame is now; a slow frame's line and the watchdog name the phase.
pub fn phase(name: &'static str) {
    let mut s = state();
    let ended = s.phase;
    s.marks.push((ended, Instant::now()));
    s.phase = name;
}

/// At the end of each frame.
pub fn frame_end() {
    let now = Instant::now();
    let mut s = state();
    let Some(start) = s.start.take() else { return };
    let ended = s.phase;
    s.marks.push((ended, now));
    if now - start < SLOW {
        return;
    }
    if s.slow_logged.is_some_and(|t| now - t < EVERY) {
        s.slow_unlogged += 1;
        return;
    }
    let (phases, more) = (breakdown(start, &s.marks), std::mem::take(&mut s.slow_unlogged));
    s.slow_logged = Some(now);
    drop(s);
    let more = if more > 0 { format!(" (and {more} slow frames since the last line)") } else { String::new() };
    log::warn!("slow frame {} ms: {phases}{more}", (now - start).as_millis());
}

/// `draw 80, dialogs 12`: each phase of 5 ms or more, in ms.
fn breakdown(start: Instant, marks: &[(&str, Instant)]) -> String {
    let mut from = start;
    let parts: Vec<String> = marks
        .iter()
        .filter_map(|&(name, end)| {
            let d = end.saturating_duration_since(from);
            from = end;
            (d >= Duration::from_millis(5)).then(|| format!("{name} {}", d.as_millis()))
        })
        .collect();
    if parts.is_empty() { "spread over every phase".into() } else { parts.join(", ") }
}

/// Starts the thread that logs a frame that doesn't end: a freeze, while it happens.
pub fn watch() {
    let _ = std::thread::Builder::new().name("watchdog".into()).spawn(|| {
        let (mut frame, mut next) = (0, STUCK);
        loop {
            std::thread::sleep(Duration::from_millis(100));
            let (f, start, phase) = {
                let s = state();
                (s.frame, s.start, s.phase)
            };
            if f != frame {
                (frame, next) = (f, STUCK);
            }
            if let Some(start) = start
                && start.elapsed() >= next
            {
                log::warn!("UI stuck for {:.1} s in {phase}{}", start.elapsed().as_secs_f32(), memory());
                next *= 2;
            }
        }
    });
}

/// `, memory 312 MB`: the app's resident memory, where the system says (Linux).
pub fn memory() -> String {
    // shortcut: Linux only, assuming 4 KB pages; add GetProcessMemoryInfo if Windows lag reports need it.
    std::fs::read_to_string("/proc/self/statm")
        .ok()
        .and_then(|s| s.split_whitespace().nth(1)?.parse::<u64>().ok())
        .map_or(String::new(), |pages| format!(", memory {} MB", pages * 4096 >> 20))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakdown_names_the_slow_phases() {
        let t = Instant::now();
        let ms = |n| t + Duration::from_millis(n);
        assert_eq!(breakdown(t, &[("start", ms(2)), ("waveform", ms(82)), ("panels", ms(84)), ("windows", ms(96))]), "waveform 80, windows 12");
        assert_eq!(breakdown(t, &[("start", ms(4)), ("panels", ms(8))]), "spread over every phase");
    }
}
