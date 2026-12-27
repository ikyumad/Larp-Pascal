//! The priority of the threads that record the title's lists
//! (`LARP_RECORD_PRIORITY`), and the measuring aid that turns three things
//! ([`TURNS`]) on and off by turns within one run
//! (`LARP_ALTERNATE_S`).
//!
//! The title's recording threads run at the priority the title gives them,
//! and other threads of the process take their processors while a frame waits
//! for them. The priority follows Vockstar 10 Series 0.2.01
//! (`VICTORY_RECORD_THREAD_PRIORITY`, Vronify, GPL-3.0-or-later), which
//! measured it on a processor of six cores.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, AtomicU8, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::Win32::System::Threading::{
    GetCurrentThread, GetCurrentThreadId, GetThreadPriority, SetThreadPriority, THREAD_PRIORITY,
};

/// No thread has asked yet ([`wanted`]).
const UNREAD: i32 = -1;

/// The steps up that recording threads are to have now.
static WANTED: AtomicI32 = AtomicI32::new(UNREAD);

/// Threads whose first change was said.
static SAID: AtomicU32 = AtomicU32::new(0);

/// The value of `LARP_RECORD_PRIORITY`: steps up, 0 to 2 (2 unless it says).
fn parse_steps(value: Option<&str>) -> i32 {
    match value.map(str::trim) {
        Some("0" | "off") => 0,
        Some("1") => 1,
        _ => 2,
    }
}

fn asked() -> i32 {
    static ASKED: OnceLock<i32> = OnceLock::new();
    *ASKED.get_or_init(|| {
        let steps = parse_steps(std::env::var("LARP_RECORD_PRIORITY").ok().as_deref());
        tracing::info!(steps, "recording threads: priority steps up (LARP_RECORD_PRIORITY)");
        steps
    })
}

/// The steps of now, read from the environment the first time.
#[cold]
fn wanted() -> i32 {
    let steps = asked();
    match WANTED.compare_exchange(UNREAD, steps, Relaxed, Relaxed) {
        Ok(_) => steps,
        Err(set) => set,
    }
}

/// The priority a thread made with `own` has with `steps` up: at most the
/// highest of the ordinary steps (2). `None`: left alone (idle, time
/// critical, or no answer).
fn raised(own: i32, steps: i32) -> Option<i32> {
    (-2..=2).contains(&own).then(|| (own + steps).min(2))
}

/// Called as the title records a draw or dispatch: this thread takes the
/// steps of now, once.
#[inline]
pub(crate) fn recording() {
    thread_local! {
        /// The steps this thread has (`UNREAD` none yet), and the priority
        /// it had before the first.
        static MINE: Cell<(i32, i32)> = const { Cell::new((UNREAD, 0)) };
    }
    let (have, own) = MINE.get();
    let now = WANTED.load(Relaxed);
    if have != now || now == UNREAD {
        MINE.set(change(have, own));
    }
}

#[cold]
fn change(have: i32, own: i32) -> (i32, i32) {
    let now = WANTED.load(Relaxed);
    let steps = if now == UNREAD { wanted() } else { now };
    // SAFETY: plain calls on this thread's own pseudo handle.
    unsafe {
        let thread = GetCurrentThread();
        let was = GetThreadPriority(thread);
        let own = if have == UNREAD { was } else { own };
        let set = match raised(own, steps) {
            Some(to) if to != was => SetThreadPriority(thread, THREAD_PRIORITY(to)).is_ok(),
            _ => false,
        };
        if have == UNREAD && SAID.fetch_add(1, Relaxed) < 32 {
            tracing::info!(thread = GetCurrentThreadId(), own, now = GetThreadPriority(thread), set, "recording thread: priority");
        }
        (steps, own)
    }
}

/// `LARP_ALTERNATE_S=<seconds>` (5 to 60; off unless set), a measuring aid,
/// never for play: the three things of [`TURNS`] go off and on by turns, so
/// that one run at one place compares them.
pub(crate) fn alternate() -> Option<Duration> {
    static EVERY: OnceLock<Option<Duration>> = OnceLock::new();
    *EVERY.get_or_init(|| {
        let every = parse_alternate(std::env::var("LARP_ALTERNATE_S").ok().as_deref());
        if let Some(every) = every {
            let keys = alternate_keys();
            if keys.is_empty() {
                tracing::info!(seconds = every.as_secs(), "alternate: no Reflex sleep, batches of 512 and object detail 0.5 go off and on by turns (LARP_ALTERNATE_S)");
            } else {
                tracing::info!(seconds = every.as_secs(), keys = %keys.join(","), "alternate: the switches of LARP_ALTERNATE_KEYS go off and on by turns, one at a time (LARP_ALTERNATE_S)");
            }
        }
        every
    })
}

fn parse_alternate(value: Option<&str>) -> Option<Duration> {
    let n = value?.trim().parse::<u64>().ok()?;
    (5..=60).contains(&n).then(|| Duration::from_secs(n))
}

/// `LARP_ALTERNATE_KEYS`: comma-separated switch names that take turns
/// (all off, the first, all off, the second, ...) over the eight turns of
/// [`TURNS`], instead of the three fixed things. Empty: the old behaviour.
fn parse_alternate_keys(value: Option<&str>) -> Vec<String> {
    value
        .map(|v| {
            v.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn alternate_keys() -> &'static [String] {
    static KEYS: OnceLock<Vec<String>> = OnceLock::new();
    KEYS.get_or_init(|| parse_alternate_keys(std::env::var("LARP_ALTERNATE_KEYS").ok().as_deref()))
}

/// Whether `LARP_ALTERNATE_KEYS` is in charge of the switches in this run.
fn keys_mode() -> bool {
    alternate().is_some() && !alternate_keys().is_empty()
}

/// The switch on in turn `at` (`None`: none, or fewer keys than turns).
fn turn_key(keys: &[String], at: usize) -> Option<&str> {
    if at % 2 == 0 {
        return None;
    }
    keys.get((at - 1) / 2).map(String::as_str)
}

/// The index of the key on in this turn (`0`: none, `1..`: [`alternate_keys`]').
fn turn_key_index(keys: &[String], at: usize) -> u8 {
    if at % 2 == 0 || (at - 1) / 2 >= keys.len() {
        return 0;
    }
    ((at - 1) / 2 + 1) as u8
}

/// The key on in this turn (`0`: none, `1..`: [`alternate_keys`]').
static KEY_TURN: AtomicU8 = AtomicU8::new(0);

/// Whether the measuring aid has the switch `name` on in this turn:
/// `None` when `LARP_ALTERNATE_KEYS` is not alternating (the switch's own
/// value decides), `Some(on)` when it is.
pub(crate) fn alternate_key(name: &str) -> Option<bool> {
    if !keys_mode() {
        return None;
    }
    let k = KEY_TURN.load(Relaxed);
    if k == 0 {
        return Some(false);
    }
    Some(alternate_keys().get(usize::from(k - 1)).is_some_and(|s| s == name))
}

/// What the turn of now has on ([`alternate`] only): [`TURNS`]' three.
static AWAKE: AtomicBool = AtomicBool::new(false);
static BIG: AtomicBool = AtomicBool::new(false);
static NEAR: AtomicBool = AtomicBool::new(false);

/// Batches of emulated mesh draws put on the title's lists so far
/// (counted with [`alternate`] only).
static FLUSHES: AtomicU64 = AtomicU64::new(0);

pub(crate) fn mesh_flushed() {
    if alternate().is_some() {
        FLUSHES.fetch_add(1, Relaxed);
    }
}

/// Whether a batch of emulated mesh draws stays open over a barrier call of
/// which nothing is left to record (`LARP_MESH_KEEP_BATCH=1`; off unless
/// set: on a GTX 1060 it took no batch away). After Larp-Navi v17.4
/// (3b69cc0, GPL-3.0-or-later).
pub(crate) fn keep_batch() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_MESH_KEEP_BATCH").is_ok_and(|v| v.trim() == "1"))
}

/// Whether the game tick begins without the driver's Reflex sleep in this
/// turn ([`alternate`] only).
pub(crate) fn turn_awake() -> bool {
    alternate().is_some() && AWAKE.load(Relaxed)
}

/// The most arena draws a batch takes in this turn ([`alternate`] only).
pub(crate) fn turn_batch_limit() -> Option<usize> {
    if keys_mode() {
        return None;
    }
    alternate().map(|_| if BIG.load(Relaxed) { 512 } else { 256 })
}

/// The object detail distance of this turn, where it is not the player's
/// own ([`alternate`] only).
pub fn turn_detail() -> Option<f32> {
    (alternate().is_some() && NEAR.load(Relaxed)).then_some(0.5)
}

/// The turns: (no Reflex sleep before the game tick, batches of 512, object
/// detail 0.5). Each differs from the one before it in one of the three, so
/// slow changes of the scene fall on all.
const TURNS: [(bool, bool, bool); 8] = [
    (false, false, false),
    (true, false, false),
    (true, true, false),
    (false, true, false),
    (false, true, true),
    (true, true, true),
    (true, false, true),
    (false, false, true),
];

/// Left out of a turn's figures: frames begun before the change, and those
/// in which the title takes up another object detail.
const SETTLE: Duration = Duration::from_millis(3000);

struct Turn {
    at: usize,
    began: Instant,
    times: Vec<u32>,
    /// Draws, and mesh batches recorded, at the first frame counted.
    counts: Option<(u64, u64)>,
}

/// A frame was presented at `now`, `interval` after the one before.
pub(crate) fn frame(now: Instant, interval: Duration) {
    static TURN: Mutex<Option<Turn>> = Mutex::new(None);
    let Some(every) = alternate() else { return };
    let mut slot = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let turn = slot.get_or_insert_with(|| Turn { at: 0, began: now, times: Vec::new(), counts: None });
    let into = now.saturating_duration_since(turn.began);
    if into >= SETTLE {
        turn.counts.get_or_insert_with(|| (crate::draw::drawn(), FLUSHES.load(Relaxed)));
        turn.times.push(interval.as_micros().min(u128::from(u32::MAX)) as u32);
    }
    if into < every {
        return;
    }
    if let Some((draws, flushes)) = turn.counts.take()
        && turn.times.len() > 1
    {
        let n = turn.times.len();
        let mean = turn.times.iter().map(|&t| f64::from(t)).sum::<f64>() / n as f64 / 1000.0;
        turn.times.sort_unstable();
        let keys = keys_mode();
        let (awake, big, near) = if keys { (false, false, false) } else { TURNS[turn.at] };
        let key = if keys { turn_key(alternate_keys(), turn.at).unwrap_or("none") } else { "none" };
        // The counts begin with the first frame's end.
        let frames = (n - 1) as f64;
        tracing::info!(
            "alternate: awake={} batch512={} detail05={} frames={n} mean_ms={mean:.2} median_ms={:.2} draws={:.0} flushes={:.1} key={key}",
            u8::from(awake),
            u8::from(big),
            u8::from(near),
            f64::from(turn.times[n / 2]) / 1000.0,
            crate::draw::drawn().saturating_sub(draws) as f64 / frames,
            FLUSHES.load(Relaxed).saturating_sub(flushes) as f64 / frames,
        );
    }
    let at = (turn.at + 1) % TURNS.len();
    let keys = keys_mode();
    let (awake, big, near) = if keys { (false, false, false) } else { TURNS[at] };
    AWAKE.store(awake, Relaxed);
    BIG.store(big, Relaxed);
    NEAR.store(near, Relaxed);
    KEY_TURN.store(if keys { turn_key_index(alternate_keys(), at) } else { 0 }, Relaxed);
    *turn = Turn { at, began: now, times: Vec::new(), counts: None };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_priority_goes_up_two_steps_unless_told() {
        assert_eq!(parse_steps(None), 2);
        assert_eq!(parse_steps(Some(" 0 ")), 0);
        assert_eq!(parse_steps(Some("off")), 0);
        assert_eq!(parse_steps(Some("1")), 1);
        assert_eq!(parse_steps(Some("2")), 2);
    }

    #[test]
    fn only_ordinary_priorities_are_raised_and_never_past_the_highest() {
        assert_eq!(raised(0, 2), Some(2));
        assert_eq!(raised(1, 2), Some(2));
        assert_eq!(raised(-2, 2), Some(0));
        assert_eq!(raised(1, 0), Some(1));
        for own in [-15, 15, i32::MAX] {
            assert_eq!(raised(own, 2), None);
        }
    }

    #[test]
    fn a_thread_goes_up_and_comes_back_to_its_own() {
        std::thread::spawn(|| {
            // SAFETY: this thread's own pseudo handle.
            let now = || unsafe { GetThreadPriority(GetCurrentThread()) };
            let own = now();
            WANTED.store(2, Relaxed);
            recording();
            assert_eq!(now(), (own + 2).min(2));
            WANTED.store(0, Relaxed);
            recording();
            assert_eq!(now(), own);
        })
        .join()
        .unwrap();
    }

    #[test]
    fn each_turn_changes_one_thing_and_all_eight_come_by() {
        for i in 0..8 {
            let (a, b) = (TURNS[i], TURNS[(i + 1) % 8]);
            assert_eq!(u8::from(a.0 != b.0) + u8::from(a.1 != b.1) + u8::from(a.2 != b.2), 1);
        }
        assert_eq!(TURNS.iter().collect::<std::collections::HashSet<_>>().len(), 8);
    }

    #[test]
    fn the_alternation_takes_sensible_seconds_only() {
        assert_eq!(parse_alternate(None), None);
        assert_eq!(parse_alternate(Some("0")), None);
        assert_eq!(parse_alternate(Some("61")), None);
        assert_eq!(parse_alternate(Some(" 12 ")), Some(Duration::from_secs(12)));
    }

    #[test]
    fn alternate_keys_take_turns_one_at_a_time() {
        let keys = parse_alternate_keys(Some(
            "LARP_MESH_SOLO_PREP, LARP_MESH_JUMBO_REFILL,,LARP_MIP_REST_COPY,LARP_COPY_EARLY",
        ));
        assert_eq!(
            keys,
            [
                "LARP_MESH_SOLO_PREP",
                "LARP_MESH_JUMBO_REFILL",
                "LARP_MIP_REST_COPY",
                "LARP_COPY_EARLY"
            ]
        );
        let names: Vec<Option<&str>> = (0..8).map(|at| turn_key(&keys, at)).collect();
        assert_eq!(
            names,
            [
                None,
                Some("LARP_MESH_SOLO_PREP"),
                None,
                Some("LARP_MESH_JUMBO_REFILL"),
                None,
                Some("LARP_MIP_REST_COPY"),
                None,
                Some("LARP_COPY_EARLY"),
            ]
        );
        let idx: Vec<u8> = (0..8).map(|at| turn_key_index(&keys, at)).collect();
        assert_eq!(idx, [0, 1, 0, 2, 0, 3, 0, 4]);
        // Fewer keys than turns: the rest stay off.
        let two = parse_alternate_keys(Some("A,B"));
        assert_eq!(turn_key(&two, 1), Some("A"));
        assert_eq!(turn_key(&two, 3), Some("B"));
        assert_eq!(turn_key(&two, 5), None);
        assert_eq!(turn_key_index(&two, 5), 0);
        assert_eq!(turn_key_index(&two, 7), 0);
        // No keys: the old three fixed things stay in charge.
        assert!(parse_alternate_keys(None).is_empty());
        assert!(parse_alternate_keys(Some("  ")).is_empty());
    }
}
