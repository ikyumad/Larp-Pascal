//! The performance panel, in a corner of the output: the processor's and the card's names; the
//! title's frame rate and frame time over the last second (with the rate frame generation
//! presents at, while it runs, in green beside the title's), a graph of the last frames' times,
//! and the session's average, slowest and fastest frames and the last minute's 1 % and 0.1 %
//! lows; the PC's and the game's CPU, RAM, VRAM and GPU use side by side (`super::telemetry`);
//! the card's memory (as use / the limit of the kept textures / budget), what of it each of
//! the layer's pools holds (`crate::hostmem`), the SDKs' own memory (XeSS, XeSS-FG, FSR-FG) and
//! what no pool names; and the host pipelines made and being made. F9
//! (`larp_hle`'s gameinput) goes through its sizes: basic (the panel up to the usage section),
//! full (the whole panel) and off. The small panel (one line painted by [`super::painted`]: the
//! rate, the frame time and the 1 % low) is shown only from the start with
//! `LARP_PERF_OVERLAY=mini` or from the menu. Shown from the start with `LARP_PERF_OVERLAY`
//! (`mini`/`small`, `basic`, or `medium`/`1`/`full`; `off`/`0`/blank for none). The settings
//! menu, in the middle, shows beside it.
//!
//! Hidden, a present reads one atomic here (and, at most every 50 ms, F9: [`poll_key`]). Shown,
//! each of the title's frames at the host's present notes its time ([`frame`]), and four times
//! a second the panel is made anew from counts kept elsewhere: atomics, the frame line's
//! per-second figures ([`second`]) and the system's queries (`super::telemetry`, sampled only
//! there); no lock of the submission path is taken.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// The panel's size: off, small (one painted line), basic (up to the usage section) or full (the
/// whole panel).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Size {
    Off = 0,
    Small = 1,
    Basic = 2,
    Full = 3,
}

impl Size {
    pub fn of(n: u32) -> Size {
        match n % 4 {
            1 => Size::Small,
            2 => Size::Basic,
            3 => Size::Full,
            _ => Size::Off,
        }
    }
}

/// The panel's size now, with the environment's start size; [`UNREAD`] until the environment was
/// read.
static SIZE: AtomicU32 = AtomicU32::new(UNREAD);
const UNREAD: u32 = u32::MAX;

/// Sessions of the panel so far: one more each time it shows after being off, so that its history
/// starts anew then but not from size to size.
static SESSION: AtomicU32 = AtomicU32::new(0);

/// The size `LARP_PERF_OVERLAY` asks for at the start.
fn start_size() -> Size {
    match std::env::var("LARP_PERF_OVERLAY").unwrap_or_default().trim().to_ascii_lowercase().as_str() {
        "" | "0" | "off" => Size::Off,
        "mini" | "small" => Size::Small,
        "basic" => Size::Basic,
        _ => Size::Full,
    }
}

/// The panel's size now.
pub fn size() -> Size {
    let s = SIZE.load(Ordering::Acquire);
    if s != UNREAD {
        return Size::of(s);
    }
    let start = start_size();
    let _ = SIZE.compare_exchange(UNREAD, start as u32, Ordering::AcqRel, Ordering::Acquire);
    Size::of(SIZE.load(Ordering::Acquire))
}

/// Whether F9 is held, as last seen.
static HELD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// F9 seen held or not (by the title's input or by [`poll_key`]): a press shows the next size.
pub fn key(held: bool) {
    if HELD.swap(held, Ordering::AcqRel) != held && held {
        toggle();
    }
}

/// F9 read while the game's window has the focus, at most every [`POLL_EVERY_MS`]: the title does not
/// poll its input at every moment (at the start, while it loads), and a press then was lost. (A
/// press is held for longer than that, and the queries are system calls: not made at each present.)
fn poll_key() {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64 + 1;
    let last = LAST.load(Ordering::Relaxed);
    if last != 0 && now - last < POLL_EVERY_MS {
        return;
    }
    LAST.store(now, Ordering::Relaxed);
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let mut pid = 0u32;
    // SAFETY: plain queries of the foreground window and the key's state.
    let ours = unsafe {
        let window = GetForegroundWindow();
        !window.is_invalid() && GetWindowThreadProcessId(window, Some(&mut pid)) != 0 && pid == std::process::id()
    };
    if ours {
        // SAFETY: as above.
        key(unsafe { GetAsyncKeyState(0x78) } as u16 & 0x8000 != 0);
    }
}

/// The time between two readings of F9 by [`poll_key`].
const POLL_EVERY_MS: u64 = 50;

/// The next size: basic, full, off, and basic again. The small panel is not in the cycle.
pub fn toggle() {
    // Under the sampler's lock, so that a panel being made as it is hidden
    // is not shown after.
    let _sampler = sampler::lock();
    let next = match size() {
        Size::Off | Size::Small => Size::Basic,
        Size::Basic => Size::Full,
        Size::Full => Size::Off,
    };
    show(next);
}

/// Shows the panel at `size` from now on (the settings menu): as F9 would after enough presses.
pub fn set_size(size: Size) {
    let _sampler = sampler::lock();
    show(size);
}

/// Shows the panel at `to` from now on, under the sampler's lock.
fn show(to: Size) {
    let from = size();
    if from == to {
        return;
    }
    if from == Size::Off && to != Size::Off {
        SESSION.fetch_add(1, Ordering::AcqRel);
    }
    SIZE.store(to as u32, Ordering::Release);
    if to == Size::Off {
        super::hide_corner();
    }
    super::painted::sized(to);
}

/// Frame generation now: frames shown for each of the title's (0: off), its name, whether it is
/// AMD's (one added to each), and whether Streamline presents the generated frames (our presents
/// then count only the title's).
pub(super) fn generation() -> (u32, &'static str, bool, bool) {
    if let Some((_, n)) = crate::xefg::status() {
        return (n, "XeSS", false, true);
    }
    if crate::slfg::live() {
        let n = crate::slfg::shown_per_frame();
        return if n > 1 { (n, "DLSS", false, true) } else { (0, "", false, true) };
    }
    match crate::dlssfg::running() {
        Some(g) => (
            crate::dlssfg::generated_each() + 1,
            g.name(),
            matches!(g, crate::dlssfg::Generator::Fsr | crate::dlssfg::Generator::Ditto),
            false,
        ),
        None => (0, "", false, false),
    }
}

/// Swap chain presents so far, on either path (the title's frames, and
/// frame generation's own with them).
static PRESENTS: AtomicU64 = AtomicU64::new(0);

/// A swap chain present was made.
pub(crate) fn presented() {
    PRESENTS.fetch_add(1, Ordering::Relaxed);
}

/// The frame line's figures of its last second, as f32 bits (NaN before
/// the first): the card's busy share in percent (NaN too while it is not
/// known), and the megabytes of title memory a frame copied.
static BUSY: AtomicU32 = AtomicU32::new(u32::MAX);
static COPIED: AtomicU32 = AtomicU32::new(u32::MAX);

/// The frame line's figures of the second just counted (`host`'s meter).
pub(crate) fn second(busy_percent: Option<f64>, copied_mb: f64) {
    BUSY.store(
        (busy_percent.unwrap_or(f64::NAN) as f32).to_bits(),
        Ordering::Relaxed,
    );
    COPIED.store((copied_mb as f32).to_bits(), Ordering::Relaxed);
}

pub(crate) use sampler::frame;

/// Frame times (ms) for the 1% low, 0.1% low, and longest frame. Both F9
/// panels use the mean duration of the slowest fraction of title frames.
pub(super) fn frame_lows(times: impl ExactSizeIterator<Item = f32>) -> Option<[f32; 3]> {
    let count = times.len();
    if count < 100 {
        return None;
    }
    let mut samples: Vec<_> = times.collect();
    let one = count.div_ceil(100);
    let tenth = count.div_ceil(1000);
    let descending = |a: &f32, b: &f32| b.total_cmp(a);
    samples.select_nth_unstable_by(one - 1, descending);
    let tail = &mut samples[..one];
    tail.sort_unstable_by(descending);
    Some([tail.iter().sum::<f32>() / one as f32, tail[..tenth].iter().sum::<f32>() / tenth as f32, tail[0]])
}

#[cfg(test)]
#[test]
fn frame_lows_match_the_sorted_tail_across_cutoffs_and_ties() {
    for n in [0usize, 99, 100, 101, 200, 999, 1000, 1001, 3600] {
        let mut times: Vec<_> = (0..n).map(|i| (i * 37 % 53 + 5) as f32).collect();
        let got = frame_lows(times.iter().copied());
        if n < 100 {
            assert_eq!(got, None);
            continue;
        }
        times.sort_by(|a, b| b.total_cmp(a));
        let mean = |k: usize| times[..k].iter().sum::<f32>() / k as f32;
        assert_eq!(got, Some([mean(n.div_ceil(100)), mean(n.div_ceil(1000)), times[0]]));
    }
}

mod sampler {
    use std::collections::VecDeque;
    use std::sync::{Mutex, MutexGuard};
    use std::time::{Duration, Instant};

    use super::super::{Band, Panel, Row, Span, Tone, telemetry};
    use crate::hostmem::{Place, Pool};
    use super::{BUSY, COPIED, Ordering, PRESENTS, SESSION, Size};

    /// The panel's width in characters with English labels: its values are
    /// laid against it, and [`Panel::fit`] widens the panel when a
    /// translated label needs more. The graph has a bar for each three
    /// pixels of the width before scaling ([`graph`] frames).
    const COLUMNS: u16 = 42;
    /// The column the PC's value ends at in the usage table (the game's
    /// ends at [`COLUMNS`]).
    const PC_END: u16 = 26;
    /// The frames the graph has bars for at a panel `columns` wide.
    fn graph(columns: u16) -> usize {
        usize::from(columns) * 4
    }
    /// How often the panel is made anew.
    const REFRESH: Duration = Duration::from_millis(250);
    /// The frames the rate and the time are of: the last second's.
    const RATE_OVER_MS: f32 = 1000.0;
    /// The frames the lows and the longest frame are of: the last minute's.
    const LOWS_OVER_MS: f32 = 60_000.0;
    /// The samples of the presents' count the presented rate is over (the
    /// last second's, at [`REFRESH`]).
    const PRESENT_SAMPLES: usize = 5;

    /// What the panel is made from, kept while it shows.
    pub(super) struct Sampler {
        /// The [`SESSION`] it was started in: shown again, it starts anew.
        session: u32,
        last: Instant,
        /// The last frames' times, milliseconds, oldest first.
        times: VecDeque<f32>,
        /// The times of the last [`LOWS_OVER_MS`] of frames, oldest first,
        /// and their sum.
        minute: VecDeque<f32>,
        minute_ms: f32,
        refreshed: Option<Instant>,
        /// The presents' count at the last refreshes, oldest first.
        presents: VecDeque<(Instant, u64)>,
        /// The widest the panel was made while it shows: it does not
        /// narrow again as a row comes and goes or a figure loses a digit,
        /// which would move every value at the refresh.
        columns: u16,
        /// The session's frames so far: count, total milliseconds, shortest
        /// and longest frame, for the average, minimum and maximum rates.
        session_frames: u64,
        session_ms: f64,
        session_shortest: f32,
        session_longest: f32,
        /// The PC's and this process's figures, sampled only at the refresh.
        sys: telemetry::Sampler,
    }

    static SAMPLER: Mutex<Option<Sampler>> = Mutex::new(None);

    pub(super) fn lock() -> MutexGuard<'static, Option<Sampler>> {
        SAMPLER.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// One of the title's frames reached the host's present (on either
    /// path).
    pub(crate) fn frame() {
        super::poll_key();
        let shown = super::size();
        if shown == Size::Off {
            return;
        }
        if shown == Size::Small {
            // (The small panel is painted: its record is `painted`'s.)
            super::super::painted::frame(PRESENTS.load(Ordering::Relaxed));
            return;
        }
        let mut held = lock();
        let shown = super::size();
        if shown != Size::Basic && shown != Size::Full {
            return;
        }
        let session = SESSION.load(Ordering::Acquire);
        let now = Instant::now();
        if held.as_ref().is_none_or(|s| s.session != session) {
            *held = Some(Sampler {
                session,
                last: now,
                times: VecDeque::with_capacity(graph(COLUMNS) + 1),
                minute: VecDeque::new(),
                minute_ms: 0.0,
                refreshed: None,
                presents: VecDeque::with_capacity(PRESENT_SAMPLES + 1),
                columns: COLUMNS,
                session_frames: 0,
                session_ms: 0.0,
                session_shortest: f32::INFINITY,
                session_longest: 0.0,
                sys: telemetry::Sampler::new(),
            });
        }
        let s = held.as_mut().expect("made above");
        if s.refreshed.is_some() {
            let ms = now.duration_since(s.last).as_secs_f32() * 1000.0;
            s.times.push_back(ms);
            while s.times.len() > graph(s.columns) {
                s.times.pop_front();
            }
            s.minute.push_back(ms);
            s.minute_ms += ms;
            while s.minute.len() > 1 && s.minute_ms - s.minute[0] >= LOWS_OVER_MS {
                s.minute_ms -= s.minute.pop_front().unwrap_or(0.0);
            }
            s.session_frames += 1;
            s.session_ms += f64::from(ms);
            s.session_shortest = s.session_shortest.min(ms);
            s.session_longest = s.session_longest.max(ms);
        }
        s.last = now;
        if s.refreshed.is_some_and(|at| now.duration_since(at) < REFRESH) {
            return;
        }
        s.refreshed = Some(now);
        s.presents.push_back((now, PRESENTS.load(Ordering::Relaxed)));
        if s.presents.len() > PRESENT_SAMPLES {
            s.presents.pop_front();
        }
        let sample = s.sys.sample(now);
        let panel = s.panel(&sample, shown == Size::Full).fit(s.columns);
        s.columns = panel.columns;
        super::super::show_in_corner(panel);
    }

    fn span(column: u16, text: impl Into<String>, tone: Tone) -> Span {
        Span {
            column,
            text: text.into(),
            tone,
        }
    }

    /// A span that ends at the panel's right edge.
    fn right(text: impl Into<String>, tone: Tone) -> Span {
        let text = text.into();
        span(COLUMNS.saturating_sub(larp_core::i18n::display_width(&text) as u16), text, tone)
    }

    /// A span that ends at `end`.
    fn at(end: u16, text: impl Into<String>, tone: Tone) -> Span {
        let text = text.into();
        span(end.saturating_sub(larp_core::i18n::display_width(&text) as u16), text, tone)
    }

    /// A row of a label at the left and its value at the right.
    fn line(label: &str, value: impl Into<String>, tone: Tone) -> Row {
        Row {
            band: Band::Plain,
            spans: vec![span(0, label, Tone::Dim), right(value, tone)],
        }
    }

    /// A row of the usage table: a label at the left, the PC's value ending
    /// at [`PC_END`] and the game's at the panel's right edge.
    fn table_row(label: &str, pc: impl Into<String>, game: impl Into<String>, tone: Tone) -> Row {
        Row {
            band: Band::Plain,
            spans: vec![span(0, label, Tone::Dim), at(PC_END, pc, tone), right(game, tone)],
        }
    }

    /// A thin line across the panel, between sections.
    fn rule() -> Row {
        Row {
            band: Band::Rule,
            spans: Vec::new(),
        }
    }

    /// A section's heading.
    fn heading(text: &str) -> Row {
        Row {
            band: Band::Plain,
            spans: vec![span(0, text, Tone::Heading)],
        }
    }

    /// The head row: the title's rate, large, "fps", the rate frame
    /// generation presents at in green beside it while it runs, and the
    /// frame time.
    pub(super) fn head(n: u32, sum: f32, shown: Option<f64>) -> Row {
        let mut spans = Vec::new();
        if n > 0 {
            let rate = format!("{:.0}", n as f32 * 1000.0 / sum);
            let mut after = rate.chars().count() as u16 * 2 + 1;
            spans.push(span(0, rate, Tone::Heading));
            spans.push(span(after, "fps", Tone::Dim));
            after += 4;
            if let Some(shown) = shown {
                let fg = larp_core::i18n::format("perf.fg_rate", &[&format!("{shown:.0}")]);
                spans.push(span(after, fg, Tone::Rgb(GENERATED)));
            }
            spans.push(right(format!("{:.1} ms", sum / n as f32), Tone::Value));
        } else {
            spans.push(span(0, "-", Tone::Dim));
            spans.push(span(3, "fps", Tone::Dim));
        }
        Row { band: Band::Head, spans }
    }

    /// A frame time as the rate it makes and itself, in the columns every
    /// such row shares: "<rate> fps  <time> ms", the time with a decimal
    /// under 100 ms.
    pub(super) fn rate_and_time(ms: f32) -> String {
        let time = if ms < 99.95 { format!("{ms:.1}") } else { format!("{ms:.0}") };
        format!("{:>3.0} fps {time:>6} ms", 1000.0 / ms.max(0.001))
    }

    fn gb(bytes: u64) -> f64 {
        bytes as f64 / f64::from(1u32 << 30)
    }

    /// A size as the pools' rows give it: GB with a decimal from 1 GB on,
    /// else MB.
    fn size(bytes: u64) -> String {
        if bytes >= 1 << 30 { format!("{:.1} GB", gb(bytes)) } else { format!("{} MB", bytes >> 20) }
    }

    /// A pool's colour, distinct from the others' on the panel's dark
    /// ground.
    fn colour(pool: Pool) -> [u8; 3] {
        match pool {
            Pool::Streamed => [86, 156, 255],
            Pool::Textures => [255, 146, 72],
            Pool::Copies => [96, 206, 124],
            Pool::FedHeap => [236, 206, 76],
            Pool::Geometry => [184, 124, 255],
            Pool::RayTracing => [255, 98, 124],
            Pool::Bind => [80, 214, 214],
            Pool::FrameGen => [244, 124, 206],
            Pool::Sharpen => [140, 232, 176],
            Pool::Upload => [168, 196, 92],
            Pool::ReadBack => [204, 164, 126],
            Pool::Diagnostics => [164, 164, 196],
            Pool::AliasPool => [226, 232, 120],
            Pool::Descriptors => [140, 180, 255],
            Pool::SwapChain => [255, 170, 110],
            Pool::Pipelines => [200, 150, 255],
        }
    }

    /// An SDK's colour on the panel, distinct from the pools' and from each
    /// other's.
    fn sdk_colour(sdk: crate::hostmem::Sdk) -> [u8; 3] {
        use crate::hostmem::Sdk;
        match sdk {
            Sdk::Xess => [255, 220, 100],
            Sdk::XessFg => [255, 110, 150],
            Sdk::FsrFg => [120, 230, 190],
            Sdk::Mvfg => [180, 230, 110],
        }
    }

    /// The rate frame generation presents at, in the head.
    const GENERATED: [u8; 3] = [132, 204, 148];

    /// The free space of the layer's heaps, what is under [`ROW_LEAST`]
    /// together, and the card's memory no pool names.
    const FREE: [u8; 3] = [112, 132, 162];
    const OTHER: [u8; 3] = [136, 140, 150];
    const UNNAMED: [u8; 3] = [84, 92, 110];

    /// A pool with less than this on the card has no row of its own.
    const ROW_LEAST: u64 = 16 << 20;

    /// The card's memory by the layer's pools, the SDKs' own memory and
    /// what no pool names, under the `VRAM` row: a bar of the pools, the
    /// free space of the layer's heaps and the SDKs stacked, largest
    /// first, and the memory no pool names after them, on a scale whose
    /// whole width is the larger of `budget` and `used` (or of what the
    /// pools hold), with a mark at the budget; then, largest first, a row
    /// for each pool of [`ROW_LEAST`] or more, its name in its colour and
    /// its size, with a bar of its share of the same scale under it; the
    /// smaller pools, whatever they are, in one row; and the SDKs and the
    /// memory no pool names in rows of their own.
    pub(super) fn memory(rows: &mut Vec<Row>, budget: u64, used: u64, sdk: &[(crate::hostmem::Sdk, u64)]) {
        memory_of(rows, budget, used, &crate::hostmem::now(), sdk);
    }

    /// [`memory`] with the account given.
    pub(super) fn memory_of(
        rows: &mut Vec<Row>,
        budget: u64,
        used: u64,
        a: &crate::hostmem::Account,
        sdk: &[(crate::hostmem::Sdk, u64)],
    ) {
        let mut pools: Vec<(&str, u64, [u8; 3])> =
            a.largest(Place::Card).into_iter().map(|(p, bytes)| (p.name(), bytes, colour(p))).collect();
        if a.free[Place::Card as usize] > 0 {
            pools.push((larp_core::i18n::text("perf.heaps_free"), a.free[Place::Card as usize], FREE));
        }
        let sdks: Vec<(&str, u64, [u8; 3])> = sdk
            .iter()
            .filter(|&&(_, bytes)| bytes > 0)
            .map(|&(s, bytes)| (s.name(), bytes, sdk_colour(s)))
            .collect();
        let sdk_total: u64 = sdks.iter().map(|p| p.1).sum();
        let named = a.total(Place::Card);
        let unnamed = used.saturating_sub(named.saturating_add(sdk_total));
        let scale = budget.max(used).max(named.saturating_add(sdk_total)).max(1);
        let share = |bytes: u64| (u128::from(bytes) * u128::from(u16::MAX) / u128::from(scale)) as u16;
        let meter = |parts: Vec<(u16, [u8; 3])>, mark: Option<u16>, thick: u8| Row {
            band: Band::Meter { parts, mark, thick },
            spans: Vec::new(),
        };
        let mut stacked_parts: Vec<(&str, u64, [u8; 3])> = pools.iter().chain(sdks.iter()).copied().collect();
        stacked_parts.sort_by_key(|&(_, bytes, _)| std::cmp::Reverse(bytes));
        let stacked = stacked_parts
            .iter()
            .map(|&(_, bytes, c)| (share(bytes), c))
            .chain([(share(unnamed), UNNAMED)])
            .collect();
        rows.push(meter(stacked, Some(share(budget)), 4));
        let small: u64 = pools.iter().filter(|p| p.1 < ROW_LEAST).map(|p| p.1).sum();
        let mut parts: Vec<(&str, u64, [u8; 3])> = pools.into_iter().filter(|p| p.1 >= ROW_LEAST).collect();
        if small > 0 {
            parts.push((larp_core::i18n::text("perf.smaller_pools"), small, OTHER));
        }
        parts.extend(sdks);
        if unnamed > 0 {
            parts.push((larp_core::i18n::text("perf.unnamed_vram"), unnamed, UNNAMED));
        }
        parts.sort_by_key(|&(_, bytes, _)| std::cmp::Reverse(bytes));
        for (name, bytes, c) in parts {
            // The remainder's name in the panel's dim tone: its colour is
            // dimmer, as its bar's place is.
            let tone = if c == UNNAMED { Tone::Dim } else { Tone::Rgb(c) };
            let spans = vec![span(0, name, tone), right(size(bytes), Tone::Text)];
            rows.push(Row { band: Band::Plain, spans });
            rows.push(meter(vec![(share(bytes), c)], None, 2));
        }
    }

    impl Sampler {
        pub(super) fn panel(&self, sample: &telemetry::Sample, full: bool) -> Panel {
            self.panel_with(sample, full, super::generation())
        }

        /// The panel with frame generation's figures given.
        pub(super) fn panel_with(
            &self,
            sample: &telemetry::Sample,
            full: bool,
            generation: (u32, &'static str, bool, bool),
        ) -> Panel {
            let mut rows = Vec::new();
            // The processor and the card the person is using.
            rows.push(Row {
                band: Band::Plain,
                spans: vec![span(0, larp_core::i18n::text("perf.processor"), Tone::Dim)],
            });
            rows.push(Row {
                band: Band::Plain,
                spans: vec![span(0, sample.cpu_name, Tone::Value)],
            });
            rows.push(Row {
                band: Band::Plain,
                spans: vec![span(0, larp_core::i18n::text("perf.graphics"), Tone::Dim)],
            });
            rows.push(Row {
                band: Band::Plain,
                spans: vec![span(0, sample.gpu_name, Tone::Value)],
            });
            rows.push(rule());

            // The title's frames: the last second's rate, large, and its
            // frame time; after the rate, in brackets, what the swap chain
            // was given while frame generation runs.
            let (mut n, mut sum) = (0u32, 0.0f32);
            for &ms in self.minute.iter().rev() {
                if sum >= RATE_OVER_MS {
                    break;
                }
                (n, sum) = (n + 1, sum + ms);
            }
            let (each, _, _, streamline) = generation;
            let shown = if streamline {
                // (Streamline presents the generated frames itself: the title's rate times them.)
                (each > 1 && n > 0).then(|| f64::from(n) * 1000.0 / f64::from(sum) * f64::from(each))
            } else {
                match (self.presents.front(), self.presents.back()) {
                    (Some(&(t0, c0)), Some(&(t1, c1))) if each > 0 && t1 > t0 => {
                        Some((c1 - c0) as f64 / t1.duration_since(t0).as_secs_f64())
                    }
                    _ => None,
                }
            };
            let longest = self.times.iter().copied().fold(0.0f32, f32::max);
            rows.push(heading(larp_core::i18n::text("perf.fps")));
            rows.push(head(n, sum, shown));
            // The frames' times, a bar each, the top of the graph the
            // longest (at least 33.3 ms, a frame at 30 fps); one more than
            // half again as long as the median is a hitch.
            let mut sorted: Vec<f32> = self.times.iter().copied().collect();
            sorted.sort_by(f32::total_cmp);
            let median = sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
            let top = longest.max(1000.0 / 30.0);
            let bars = self
                .times
                .iter()
                .map(|&ms| {
                    let tone = if ms > 1.5 * median { Tone::Fixed } else { Tone::Value };
                    ((ms / top * 255.0).clamp(0.0, 255.0) as u8, tone)
                })
                .collect();
            rows.push(Row {
                band: Band::Bars(bars),
                spans: Vec::new(),
            });
            // The session's frames: the average, the slowest (minimum rate)
            // and the fastest (maximum rate); then the last minute's slowest
            // hundredth and thousandth as the mean of those frames' times.
            let (avg, slowest, fastest) = if self.session_frames == 0 {
                (None, None, None)
            } else {
                let mean = (self.session_ms / self.session_frames as f64) as f32;
                (Some(mean), Some(self.session_longest), Some(self.session_shortest))
            };
            for (key, ms) in [("perf.avg", avg), ("perf.min", slowest), ("perf.max", fastest)] {
                rows.push(match ms {
                    Some(ms) => line(larp_core::i18n::text(key), rate_and_time(ms), Tone::Value),
                    None => line(larp_core::i18n::text(key), "-", Tone::Dim),
                });
            }
            if let Some([one, tenth, _]) = super::frame_lows(self.minute.iter().copied()) {
                rows.push(line(larp_core::i18n::text("perf.1pct_low"), rate_and_time(one), Tone::Value));
                rows.push(line(larp_core::i18n::text("perf.01pct_low"), rate_and_time(tenth), Tone::Value));
            } else {
                for key in ["perf.1pct_low", "perf.01pct_low"] {
                    rows.push(line(larp_core::i18n::text(key), "-", Tone::Dim));
                }
            }
            rows.push(rule());

            // The PC's and the game's use, side by side.
            rows.push(Row {
                band: Band::Plain,
                spans: vec![
                    span(0, larp_core::i18n::text("perf.usage"), Tone::Heading),
                    at(PC_END, larp_core::i18n::text("perf.pc"), Tone::Dim),
                    right(larp_core::i18n::text("perf.game"), Tone::Dim),
                ],
            });
            let pct = |v: Option<f32>| v.map_or_else(|| "-".to_owned(), |v| format!("{v:.0}%"));
            rows.push(table_row(larp_core::i18n::text("perf.cpu"), pct(sample.cpu_pc), pct(sample.cpu_game), Tone::Value));
            let ram_pc = if sample.ram_total > 0 {
                format!("{:.1}/{:.1} GB", gb(sample.ram_used), gb(sample.ram_total))
            } else {
                "-".to_owned()
            };
            let ram_game = if sample.ram_game > 0 { format!("{:.1} GB", gb(sample.ram_game)) } else { "-".to_owned() };
            rows.push(table_row(larp_core::i18n::text("perf.ram"), ram_pc, ram_game, Tone::Value));
            let vram_pc = match (sample.vram_pc, sample.vram_total) {
                (Some(used), total) if total > 0 => format!("{:.1}/{:.1} GB", gb(used), gb(total)),
                _ => "-".to_owned(),
            };
            let vram_game = if sample.vram_game > 0 { format!("{:.1} GB", gb(sample.vram_game)) } else { "-".to_owned() };
            rows.push(table_row(larp_core::i18n::text("perf.vram"), vram_pc, vram_game, Tone::Value));
            // The card's busy share: the system's GPU counters when they answer, else the
            // layer's own card clock (`perf::second`'s figure).
            let [busy, copied] = [&BUSY, &COPIED].map(|v| f32::from_bits(v.load(Ordering::Relaxed)));
            let busy = (!busy.is_nan()).then_some(busy);
            let gpu_pc = sample.gpu_pc.or(busy);
            let gpu_game = sample.gpu_game.or(busy);
            rows.push(table_row(larp_core::i18n::text("perf.gpu"), pct(gpu_pc), pct(gpu_game), Tone::Value));
            let copied_text = if copied.is_nan() { "-".to_owned() } else { format!("{copied:.0} MB") };
            rows.push(table_row(larp_core::i18n::text("perf.copy_frame"), "-", copied_text, Tone::Value));

            if full {
                rows.push(rule());

                // The card's memory: in use, the target the layer aims to stay under
                // (`crate::cardmem`) and the budget, then that memory by the layer's
                // pools ([`memory`]); and the PC's memory shared with the card once
                // it is used.
                rows.push(heading(larp_core::i18n::text("perf.vram_pools")));
                if let Some(g) = sample.vram_groups {
                    let over = |group: [u64; 4]| if group[1] > group[0] { Tone::Fixed } else { Tone::Value };
                    let target = crate::cardmem::last_figures().map_or(g[0][0], |f| f.target());
                    rows.push(line("VRAM", format!("{:.1} / {:.1} / {:.1} GB", gb(g[0][1]), gb(target), gb(g[0][0])), over(g[0])));
                    memory(&mut rows, g[0][0], g[0][1], &crate::hostmem::sdk_now());
                    if g[1][1] >= 1 << 29 {
                        rows.push(line(
                            larp_core::i18n::text("perf.shared"),
                            format!("{:.1} / {:.1} GB", gb(g[1][1]), gb(g[1][0])),
                            over(g[1]),
                        ));
                    }
                }
                rows.push(rule());

                // Host pipelines made and loaded so far; and, while any is being
                // made, those being made now and those queued behind them (the
                // queue's count holds both); and the process's committed private
                // memory, labelled Commit, not RAM: it counts pages committed
                // whether in the PC's physical memory or not, so it reads above
                // the resident figure (`super::telemetry`'s process counters).
                rows.push(heading(larp_core::i18n::text("perf.system")));
                let [made, loaded, making, waiting] = crate::pipeline::host_counts();
                rows.push(line(larp_core::i18n::text("perf.pipelines"), format!("{}", made + loaded), Tone::Value));
                if waiting > 0 {
                    let queued = waiting.saturating_sub(making);
                    rows.push(line(
                        larp_core::i18n::text("perf.compiling"),
                        larp_core::i18n::format("perf.compiling_detail", &[&making, &queued]),
                        Tone::Fixed,
                    ));
                }
                rows.push(line("Commit", format!("{:.1} GB", gb(sample.commit_game)), Tone::Value));
            }
            Panel { columns: COLUMNS, rows }
        }
    }

    /// A sampler with a minute of synthetic frame times (60 to 82 ms), for
    /// the picture and bench tests.
    #[cfg(test)]
    pub(super) fn test_sampler() -> Sampler {
        let mut s = Sampler {
            session: 0,
            last: Instant::now(),
            times: VecDeque::new(),
            minute: VecDeque::new(),
            minute_ms: 0.0,
            refreshed: Some(Instant::now()),
            presents: VecDeque::new(),
            columns: COLUMNS,
            session_frames: 0,
            session_ms: 0.0,
            session_shortest: f32::INFINITY,
            session_longest: 0.0,
            sys: telemetry::Sampler::new(),
        };
        for i in 0..600 {
            let ms = 60.0 + ((i * 37) % 23) as f32;
            s.times.push_back(ms);
            while s.times.len() > graph(s.columns) {
                s.times.pop_front();
            }
            s.minute.push_back(ms);
            s.minute_ms += ms;
            s.session_frames += 1;
            s.session_ms += f64::from(ms);
            s.session_shortest = s.session_shortest.min(ms);
            s.session_longest = s.session_longest.max(ms);
        }
        s
    }

    /// Sample figures for the picture and bench tests.
    #[cfg(test)]
    pub(super) fn test_sample() -> telemetry::Sample {
        telemetry::Sample {
            cpu_pc: Some(23.0),
            cpu_game: Some(18.0),
            ram_used: 9_900_000_000,
            ram_total: 17_000_000_000,
            ram_game: 4_400_000_000,
            commit_game: 15_800_000_000,
            vram_game: 5_150_000_000,
            vram_budget: 5_400_000_000,
            vram_total: 6_442_450_944,
            vram_pc: Some(5_300_000_000),
            gpu_pc: Some(97.0),
            gpu_game: Some(96.0),
            vram_groups: Some([[5_400_000_000, 5_150_000_000, 0, 0], [7_800_000_000, 1_100_000_000, 0, 0]]),
            cpu_name: "AMD Ryzen 5 3600 6-Core Processor",
            gpu_name: "NVIDIA GeForce GTX 1060 6GB",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Tone;
    use super::*;
    use std::time::Instant;

    /// Renders the basic and full panels with sample figures, and the
    /// basic panel with frame generation on, to PPM files where
    /// `LARP_PANEL_PICTURES` says (nothing is written without it). The
    /// SDKs' figures are those the test arm measures (XeSS quality +
    /// XeSS-FG 2x).
    #[test]
    fn pictures() {
        let Some(dir) = std::env::var_os("LARP_PANEL_PICTURES") else {
            return;
        };
        if let Ok(lang) = std::env::var("LARP_PANEL_LANG") {
            larp_core::i18n::initialize(Some(&lang));
        }
        crate::hostmem::sdk_measured(crate::hostmem::Sdk::Xess, 240 << 20);
        crate::hostmem::sdk_measured(crate::hostmem::Sdk::XessFg, 200 << 20);
        let named = [
            (crate::hostmem::Pool::Descriptors, 30u64 << 20),
            (crate::hostmem::Pool::SwapChain, 24 << 20),
            (crate::hostmem::Pool::Pipelines, 24 << 20),
        ];
        for &(pool, bytes) in &named {
            crate::hostmem::piece(pool, crate::hostmem::Place::Card, bytes);
        }
        let sampler = sampler::test_sampler();
        let sample = sampler::test_sample();
        let panels = [
            ("basic", sampler.panel(&sample, false)),
            ("full", sampler.panel(&sample, true)),
            ("basic-fg", sampler.panel_with(&sample, false, (2, "XeSS", false, true))),
        ];
        for (name, panel) in panels {
            let panel = panel.fit(42);
            let pic = super::super::raster(&panel, super::super::Look::corner(0.75));
            let mut out = format!("P6 {} {} 255\n", pic.width, pic.height).into_bytes();
            for p in &pic.pixels {
                out.extend_from_slice(p);
            }
            std::fs::write(std::path::Path::new(&dir).join(format!("{name}.ppm")), out).expect("written");
        }
        crate::hostmem::sdk_measured(crate::hostmem::Sdk::Xess, 0);
        crate::hostmem::sdk_measured(crate::hostmem::Sdk::XessFg, 0);
        for &(pool, bytes) in &named {
            crate::hostmem::piece_back(pool, crate::hostmem::Place::Card, bytes);
        }
    }

    fn stats(mut v: Vec<f64>) -> (f64, f64, f64, f64) {
        v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let median = v[v.len() / 2];
        let mean = v.iter().sum::<f64>() / v.len() as f64;
        let p99 = v[(v.len() * 99 / 100).min(v.len() - 1)];
        (median, mean, p99, *v.last().unwrap_or(&0.0))
    }

    /// Measures the system calls, the panel build, the raster and the
    /// encode: the cost of one refresh (4 Hz) and of the picture made from
    /// it. Run with `--ignored overlay_bench_refresh --nocapture`.
    #[test]
    #[ignore = "benchmark: measures the panel's sampling and refresh cost"]
    fn overlay_bench_refresh() {
        let n = 200;
        println!("== system calls (us): median / mean / max");
        for (name, m, a, x) in super::super::telemetry::bench_calls(n) {
            println!("  {name:<44} {m:8.1} {a:8.1} {x:8.1}");
        }
        let sample = sampler::test_sample();
        let s = sampler::test_sampler();
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            let t = Instant::now();
            let p = s.panel(&sample, true).fit(42);
            std::hint::black_box(&p);
            v.push(t.elapsed().as_secs_f64() * 1e6);
        }
        let (m, a, _, x) = stats(v);
        println!("== panel build (us): median {m:.1} mean {a:.1} max {x:.1}");
        let panel = s.panel(&sample, true).fit(42);
        let look = super::super::Look::corner(0.75);
        let mut v = Vec::with_capacity(50);
        for _ in 0..50 {
            let t = Instant::now();
            let p = super::super::raster(&panel, look);
            std::hint::black_box(&p);
            v.push(t.elapsed().as_secs_f64() * 1e6);
        }
        let (m, a, _, x) = stats(v);
        let pic = super::super::raster(&panel, look);
        println!(
            "== raster (us): median {m:.1} mean {a:.1} max {x:.1}; panel {} cols x {} rows, picture {}x{}",
            panel.columns,
            panel.rows.len(),
            pic.width,
            pic.height
        );
        let mut buf = vec![0u8; pic.width as usize * pic.height as usize * 4];
        let mut v = Vec::with_capacity(50);
        for _ in 0..50 {
            let t = Instant::now();
            // SAFETY: the buffer holds the picture's rows.
            unsafe { super::super::encode(&pic, super::super::Texel::Rgba8, buf.as_mut_ptr(), pic.width as usize * 4) };
            v.push(t.elapsed().as_secs_f64() * 1e6);
        }
        let (m, a, _, x) = stats(v);
        println!("== encode (us): median {m:.1} mean {a:.1} max {x:.1}; upload {} KB", buf.len() / 1024);
        let mut v = Vec::with_capacity(50);
        for _ in 0..50 {
            let t = Instant::now();
            let c = panel.clone();
            std::hint::black_box(&c);
            v.push(t.elapsed().as_secs_f64() * 1e6);
        }
        let (m, a, _, x) = stats(v);
        println!("== panel clone (us): median {m:.1} mean {a:.1} max {x:.1}");
    }

    /// Compares the present path with the panel off and on (full): the
    /// per-present cost and the refresh spikes. Run with
    /// `--ignored overlay_bench_present --nocapture`.
    #[test]
    #[ignore = "benchmark: compares the present path with the panel off and on"]
    fn overlay_bench_present() {
        let _ = super::size();
        super::SIZE.store(Size::Off as u32, Ordering::Release);
        let t0 = Instant::now();
        let mut calls = 0u64;
        while t0.elapsed().as_secs_f64() < 1.0 {
            super::frame();
            calls += 1;
        }
        let off_ns = t0.elapsed().as_secs_f64() * 1e9 / calls as f64;
        let t0 = Instant::now();
        for _ in 0..1_000_000 {
            std::hint::black_box(super::presented());
        }
        let presented_ns = t0.elapsed().as_secs_f64() * 1e9 / 1_000_000.0;
        let t0 = Instant::now();
        for _ in 0..1_000_000 {
            std::hint::black_box(super::super::shown());
        }
        let shown_ns = t0.elapsed().as_secs_f64() * 1e9 / 1_000_000.0;
        super::SIZE.store(Size::Full as u32, Ordering::Release);
        let mut v = Vec::new();
        let start = Instant::now();
        let mut next = start;
        while start.elapsed().as_secs_f64() < 2.0 {
            let t = Instant::now();
            super::frame();
            v.push(t.elapsed().as_secs_f64() * 1e6);
            next += std::time::Duration::from_millis(1);
            while Instant::now() < next {
                std::hint::spin_loop();
            }
        }
        super::SIZE.store(Size::Off as u32, Ordering::Release);
        super::super::hide_corner();
        let refreshes = v.iter().filter(|&&us| us > 100.0).count();
        let (median, mean, p99, max) = stats(v.clone());
        let quiet: Vec<f64> = v.iter().copied().filter(|&us| us < 100.0).collect();
        let quiet_mean = quiet.iter().sum::<f64>() / quiet.len().max(1) as f64;
        println!("== present path:");
        println!(
            "  panel off: frame() {off_ns:.0} ns/present; presented() {presented_ns:.1} ns; overlay::shown() {shown_ns:.1} ns"
        );
        println!(
            "  panel on (full): {} presents, {refreshes} refreshes; per present us: median {median:.2} mean {mean:.2} p99 {p99:.2} max {max:.2}; without the refresh {quiet_mean:.2}",
            v.len()
        );
    }

    /// The panel starts with the processor's and the card's names (no
    /// heading above them), shows the rates and the use table in its basic
    /// size, and the card's memory by pool and the host pipelines only in
    /// its full size.
    #[test]
    fn panel_shows_models_use_and_rates() {
        larp_core::i18n::initialize(Some("en"));
        let sampler = sampler::test_sampler();
        let sample = sampler::test_sample();
        let basic = sampler.panel(&sample, false).fit(42);
        let texts: Vec<String> = basic.rows.iter().flat_map(|r| r.spans.iter().map(|s| s.text.clone())).collect();
        let has = |texts: &[String], want: &str| texts.iter().any(|t| t == want);
        assert_eq!(basic.rows[0].spans[0].text, "Processor");
        for want in [
            "Processor",
            "AMD Ryzen 5 3600 6-Core Processor",
            "Graphics card",
            "NVIDIA GeForce GTX 1060 6GB",
            "FPS",
            "Average",
            "Min",
            "Max",
            "1% low",
            "0.1% low",
            "Usage",
            "PC",
            "Game",
            "CPU",
            "23%",
            "18%",
            "RAM",
            "9.2/15.8 GB",
            "4.1 GB",
            "VRAM",
            "4.9/6.0 GB",
            "4.8 GB",
            "GPU",
            "97%",
            "96%",
            "Copy/frame",
        ] {
            assert!(has(&texts, want), "missing {want:?} in {texts:?}");
        }
        for absent in ["Models", "VRAM by pool", "named by no pool", "shared", "System", "Commit"] {
            assert!(!has(&texts, absent), "unexpected {absent:?} in {texts:?}");
        }
        // The session's average, slowest and fastest frames: 60 to 82 ms.
        assert!(has(&texts, " 14 fps   71.0 ms"), "{texts:?}");
        assert!(has(&texts, " 12 fps   82.0 ms"), "{texts:?}");
        assert!(has(&texts, " 17 fps   60.0 ms"), "{texts:?}");

        let full = sampler.panel(&sample, true).fit(42);
        let texts: Vec<String> = full.rows.iter().flat_map(|r| r.spans.iter().map(|s| s.text.clone())).collect();
        assert_eq!(full.rows[0].spans[0].text, "Processor");
        for want in [
            "Processor",
            "Graphics card",
            "FPS",
            "Usage",
            "Copy/frame",
            "VRAM by pool",
            "named by no pool",
            "shared",
            "System",
            "pipelines",
            "Commit",
            "14.7 GB",
        ] {
            assert!(has(&texts, want), "missing {want:?} in {texts:?}");
        }
    }

    /// The card's memory names the SDKs' own memory in rows of their own
    /// and leaves the rest (the runtime's and the driver's) in the row of
    /// what no pool names, even when that is small.
    #[test]
    fn memory_shows_the_sdks_and_the_rest_unnamed() {
        use crate::hostmem::{Account, POOLS, Sdk};
        larp_core::i18n::initialize(Some("en"));
        let mb = |n: u64| n << 20;
        let empty = Account { pools: [[0; 2]; POOLS.len()], free: [0; 2], streamed_free: 0 };
        let mut rows = Vec::new();
        sampler::memory_of(
            &mut rows,
            mb(6000),
            mb(5150),
            &empty,
            &[(Sdk::Xess, mb(240)), (Sdk::XessFg, mb(200)), (Sdk::FsrFg, 0), (Sdk::Mvfg, 0)],
        );
        let texts: Vec<String> = rows.iter().flat_map(|r| r.spans.iter().map(|s| s.text.clone())).collect();
        let has = |want: &str| texts.iter().any(|t| t == want);
        assert!(has("XeSS"), "{texts:?}");
        assert!(has("240 MB"), "{texts:?}");
        assert!(has("XeSS-FG"), "{texts:?}");
        assert!(has("200 MB"), "{texts:?}");
        assert!(!has("FSR-FG"), "{texts:?}");
        // 5150 - 240 - 200 = 4710 MB left unnamed (4.6 GB).
        assert!(has("named by no pool"), "{texts:?}");
        assert!(has("4.6 GB"), "{texts:?}");

        // A small remainder is still a row of its own, not lumped with the
        // smaller pools.
        let mut rows = Vec::new();
        sampler::memory_of(&mut rows, mb(6000), mb(446), &empty, &[(Sdk::Xess, mb(240)), (Sdk::XessFg, mb(200))]);
        let texts: Vec<String> = rows.iter().flat_map(|r| r.spans.iter().map(|s| s.text.clone())).collect();
        let has = |want: &str| texts.iter().any(|t| t == want);
        assert!(has("named by no pool"), "{texts:?}");
        assert!(has("6 MB"), "{texts:?}");
    }

    /// The head shows the rate frame generation presents at in green
    /// beside the title's own rate, with its label; with frame generation
    /// off, only the title's rate.
    #[test]
    fn head_puts_the_fg_rate_beside_the_real_one_in_green() {
        larp_core::i18n::initialize(Some("en"));
        let row = sampler::head(14, 1000.0, Some(26.0));
        let spans: Vec<(&str, u16, Tone)> = row.spans.iter().map(|s| (s.text.as_str(), s.column, s.tone)).collect();
        assert_eq!(
            spans,
            vec![
                ("14", 0, Tone::Heading),
                ("fps", 5, Tone::Dim),
                ("26 fps with FG", 9, Tone::Rgb([132, 204, 148])),
                ("71.4 ms", 35, Tone::Value),
            ]
        );
        let row = sampler::head(14, 1000.0, None);
        let spans: Vec<(&str, u16, Tone)> = row.spans.iter().map(|s| (s.text.as_str(), s.column, s.tone)).collect();
        assert_eq!(
            spans,
            vec![
                ("14", 0, Tone::Heading),
                ("fps", 5, Tone::Dim),
                ("71.4 ms", 35, Tone::Value),
            ]
        );
    }

    /// F9 goes through the basic panel, the full panel and off; the small
    /// panel is not in the cycle.
    #[test]
    fn f9_goes_through_basic_full_and_off() {
        super::SIZE.store(Size::Off as u32, Ordering::Release);
        super::toggle();
        assert_eq!(super::size(), Size::Basic);
        super::toggle();
        assert_eq!(super::size(), Size::Full);
        super::toggle();
        assert_eq!(super::size(), Size::Off);
        super::set_size(Size::Small);
        assert_eq!(super::size(), Size::Small);
        super::toggle();
        assert_eq!(super::size(), Size::Basic);
        super::set_size(Size::Off);
        assert_eq!(super::size(), Size::Off);
        assert_eq!(Size::of(0), Size::Off);
        assert_eq!(Size::of(1), Size::Small);
        assert_eq!(Size::of(2), Size::Basic);
        assert_eq!(Size::of(3), Size::Full);
        assert_eq!(Size::of(4), Size::Off);
    }

    /// Prints two samples 300 ms apart, to check the figures on this PC.
    /// Run with `--ignored overlay_sample_prints --nocapture`.
    #[test]
    #[ignore = "manual: prints the PC's and this process's figures"]
    fn overlay_sample_prints() {
        let mut s = super::super::telemetry::Sampler::new();
        let a = s.sample(Instant::now());
        std::thread::sleep(std::time::Duration::from_millis(300));
        let b = s.sample(Instant::now());
        // The GPU counters' query is primed on its own thread (the first collect can take ~0.5 s).
        let mut c = b.clone();
        for _ in 0..40 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            c = s.sample(Instant::now());
            if c.gpu_pc.is_some() || c.vram_pc.is_some() {
                break;
            }
        }
        println!(
            "first:  cpu_pc={:?} cpu_game={:?} ram={}/{} game={} commit={} vram={}/{} total={} vram_pc={:?} gpu_pc={:?} gpu_game={:?} groups={:?} cpu={:?} gpu={:?}",
            a.cpu_pc,
            a.cpu_game,
            a.ram_used,
            a.ram_total,
            a.ram_game,
            a.commit_game,
            a.vram_game,
            a.vram_budget,
            a.vram_total,
            a.vram_pc,
            a.gpu_pc,
            a.gpu_game,
            a.vram_groups,
            a.cpu_name,
            a.gpu_name
        );
        println!(
            "second: cpu_pc={:?} cpu_game={:?} ram={}/{} game={} commit={} vram={}/{} total={} vram_pc={:?} gpu_pc={:?} gpu_game={:?} groups={:?}",
            b.cpu_pc,
            b.cpu_game,
            b.ram_used,
            b.ram_total,
            b.ram_game,
            b.commit_game,
            b.vram_game,
            b.vram_budget,
            b.vram_total,
            b.vram_pc,
            b.gpu_pc,
            b.gpu_game,
            b.vram_groups
        );
        println!(
            "later:  cpu_pc={:?} cpu_game={:?} vram_pc={:?} gpu_pc={:?} gpu_game={:?}",
            c.cpu_pc, c.cpu_game, c.vram_pc, c.gpu_pc, c.gpu_game
        );
    }

    #[test]
    fn rate_and_time_formats_the_rate_and_the_time() {
        assert_eq!(sampler::rate_and_time(71.4), " 14 fps   71.4 ms");
        assert_eq!(sampler::rate_and_time(100.0), " 10 fps    100 ms");
        assert_eq!(sampler::rate_and_time(16.6667), " 60 fps   16.7 ms");
        assert_eq!(sampler::rate_and_time(0.0), "1000000 fps    0.0 ms");
    }
}
