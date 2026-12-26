//! `LARP_CPU_CENSUS=1`: where the CPU time goes that the frame lines do
//! not take apart, logged with them as `cpu census:` lines, all per frame:
//!
//! - the submit thread's stages ([`Stage`]), each with its own time alone (a
//!   stage inside another is taken out of it), inside the frame line's
//!   "preparing" and outside it;
//! - why each batch of emulated mesh draws was recorded ([`Cause`]), and how
//!   many draws it had;
//! - how much of [`crate::draw::State`]'s table lists is work repeated: the
//!   calls that could be skipped whole ([`Call`]) and why the others could
//!   not;
//! - why the entries whose work was owed again in those lists were owed
//!   ([`Why`]), and how often reading them gave no steady answer
//!   ([`NoAnswer`]).
//!
//! It measures and changes nothing. Off by default: then every site costs
//! one check of a static flag, reads no clock and writes no counter.
//! The counts of the recording threads are each thread's own and go to the
//! totals [`TOGETHER`] events at a time; up to that many of each thread are
//! in the next report.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

/// Whether `LARP_CPU_CENSUS` is `1` (read once).
#[inline]
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LARP_CPU_CENSUS").is_some_and(|v| v.to_str().is_some_and(|v| v.trim() == "1")))
}

// ---------------------------------------------------------------- stages

/// A stage of the submit path (or of the landed lists' thread).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Stage {
    Sweep,
    Lock,
    CardWait,
    Plan,
    Before,
    Ask,
    StepsSetup,
    StepCopy,
    StepFill,
    StepRefresh,
    StepHost,
    StepGpuWrite,
    FlushAll,
    FlushOne,
    Preludes,
    ListOther,
    ListClose,
    CopyBack,
    Snapshots,
    Textures,
    Objects,
    SmallSend,
    Sparse,
    CardBefore,
    Touch,
    Execute,
    Signal,
    After,
    Join,
    Merge,
    Recycle,
}

const STAGES: usize = 31;

const STAGE_NAMES: [&str; STAGES] = [
    "sweep",
    "submission lock",
    "waits for the card (not in preparing)",
    "card order plan and blocking check",
    "before preparing (make_waiting, order, object_send)",
    "write-watch asking",
    "steps: per list setup",
    "steps: title buffer copies",
    "steps: fills",
    "steps: refreshes gathered",
    "steps: host work",
    "steps: shader writes declared",
    "refreshes flushed (all)",
    "refresh flushed (one, before a shader write)",
    "preludes and sync lists",
    "other per list work (layouts, hud, skips)",
    "list closes (deferred mesh flush included)",
    "copyback::behind",
    "snapshots",
    "texture and piece sends",
    "buffer object uses",
    "small and heap sends",
    "copy signal and tile mappings",
    "card_before (compare lists) and declared writes",
    "cross-queue touch and waits",
    "ExecuteCommandLists",
    "queue Signal",
    "after the send (ranges, writes)",
    "join the line of flights",
    "list merge (coalesce)",
    "list recycle",
];

const DEPTH: usize = 12;

/// The stages this thread is in, and what it has summed since it was last
/// in none: by whether it was inside "preparing", nanoseconds and times.
struct Stack {
    at: [u8; DEPTH],
    depth: usize,
    mark: Option<Instant>,
    inside: bool,
    nanos: [[u64; STAGES]; 2],
    times: [[u64; STAGES]; 2],
}

impl Stack {
    const fn new() -> Stack {
        Stack { at: [0; DEPTH], depth: 0, mark: None, inside: false, nanos: [[0; STAGES]; 2], times: [[0; STAGES]; 2] }
    }

    /// The time since the last mark goes to the stage on top.
    fn charge(&mut self, now: Instant) {
        if self.depth > 0
            && let Some(mark) = self.mark
        {
            let top = usize::from(self.at[self.depth - 1]);
            self.nanos[usize::from(self.inside)][top] += now.saturating_duration_since(mark).as_nanos() as u64;
        }
        self.mark = Some(now);
    }

    fn enter(&mut self, stage: Stage, now: Instant) -> bool {
        if self.depth == DEPTH {
            return false;
        }
        self.charge(now);
        self.at[self.depth] = stage as u8;
        self.depth += 1;
        self.times[usize::from(self.inside)][stage as usize] += 1;
        true
    }

    /// The stage on top becomes `stage` (nothing outside every stage).
    fn to(&mut self, stage: Stage, now: impl FnOnce() -> Instant) {
        if self.depth == 0 {
            return;
        }
        self.times[usize::from(self.inside)][stage as usize] += 1;
        if self.at[self.depth - 1] != stage as u8 {
            self.charge(now());
            self.at[self.depth - 1] = stage as u8;
        }
    }

    /// Leaves the stage on top; true when in none any more.
    fn exit(&mut self, now: Instant) -> bool {
        self.charge(now);
        self.depth = self.depth.saturating_sub(1);
        if self.depth == 0 {
            self.mark = None;
            self.inside = false;
        }
        self.depth == 0
    }

    /// Adds what was summed to `totals` ([inside][stage] nanoseconds, then
    /// times) and zeroes it.
    fn publish(&mut self, totals: &[[[AtomicU64; STAGES]; 2]; 2]) {
        for inside in 0..2 {
            for s in 0..STAGES {
                for (kind, sum) in [&mut self.nanos, &mut self.times].into_iter().enumerate() {
                    let v = std::mem::take(&mut sum[inside][s]);
                    if v != 0 {
                        totals[kind][inside][s].fetch_add(v, Relaxed);
                    }
                }
            }
        }
    }
}

thread_local! {
    static STACK: RefCell<Stack> = const { RefCell::new(Stack::new()) };
}

/// Nanoseconds and times, by [inside preparing][stage].
static STAGE_TOTALS: [[[AtomicU64; STAGES]; 2]; 2] =
    [const { [const { [const { AtomicU64::new(0) }; STAGES] }; 2] }; 2];
/// Microseconds of "preparing" and submissions counted in it.
static PREPARING: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// In a stage until it goes.
#[must_use]
pub(crate) struct In(bool);

impl Drop for In {
    #[inline]
    fn drop(&mut self) {
        if !self.0 {
            return;
        }
        STACK.with(|s| {
            let mut s = s.borrow_mut();
            if s.exit(Instant::now()) {
                s.publish(&STAGE_TOTALS);
            }
        });
    }
}

/// In `stage` until the guard goes, from anywhere.
#[inline]
pub(crate) fn enter(stage: Stage) -> In {
    if !on() {
        return In(false);
    }
    In(STACK.with(|s| s.borrow_mut().enter(stage, Instant::now())))
}

/// [`enter`], only on a thread already in a stage (the others' calls of the
/// same code are not the submit path's).
#[inline]
pub(crate) fn inner(stage: Stage) -> In {
    if !on() {
        return In(false);
    }
    In(STACK.with(|s| {
        let mut s = s.borrow_mut();
        s.depth > 0 && s.enter(stage, Instant::now())
    }))
}

/// The next stage in place of the one this thread is in.
#[inline]
pub(crate) fn to(stage: Stage) {
    if !on() {
        return;
    }
    STACK.with(|s| s.borrow_mut().to(stage, Instant::now));
}

/// The frame line's "preparing" begins (`true`) or ends on this thread.
#[inline]
pub(crate) fn window(inside: bool) {
    if !on() {
        return;
    }
    STACK.with(|s| {
        let mut s = s.borrow_mut();
        s.charge(Instant::now());
        s.inside = inside;
    });
}

/// `us` microseconds counted as "preparing" for one submission.
#[inline]
pub(crate) fn preparing(us: u64) {
    if !on() {
        return;
    }
    PREPARING[0].fetch_add(us, Relaxed);
    PREPARING[1].fetch_add(1, Relaxed);
}

// ---------------------------------------------------------- thread tallies

/// Events a thread counts for itself before they go to the totals.
const TOGETHER: u32 = 64;

struct Tally<const N: usize> {
    cells: [Cell<u64>; N],
    events: Cell<u32>,
}

impl<const N: usize> Tally<N> {
    const fn new() -> Self {
        Tally { cells: [const { Cell::new(0) }; N], events: Cell::new(0) }
    }

    /// One event: `adds` (place, by), sent to `totals` every [`TOGETHER`].
    fn event(&self, totals: &[AtomicU64; N], adds: &[(usize, u64)]) {
        for &(at, by) in adds {
            self.cells[at].set(self.cells[at].get() + by);
        }
        self.events.set(self.events.get() + 1);
        if self.events.get() < TOGETHER {
            return;
        }
        self.events.set(0);
        for (total, cell) in totals.iter().zip(&self.cells) {
            let v = cell.take();
            if v != 0 {
                total.fetch_add(v, Relaxed);
            }
        }
    }
}

// ----------------------------------------------------------- mesh flushes

/// Why a batch of emulated mesh draws was recorded.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Cause {
    /// Forced by the next draw: the arena's draws, indices or items.
    Arena,
    /// Forced: the jumbo ring slot is in the batch.
    Jumbo,
    /// Forced: a regular ring slot is in the batch, or the batch is full.
    Slot,
    Targets,
    CopyClear,
    Barrier,
    Compute,
    Cut,
    Close,
    HeapsOrPass,
    CommonDraw,
    MeshOutside,
    Other,
}

const CAUSES: usize = 13;

const CAUSE_NAMES: [&str; CAUSES] = [
    "arena full",
    "jumbo slot collision",
    "regular slot collision or batch full",
    "render targets",
    "copy/clear/resolve",
    "title barrier or sync",
    "title compute",
    "list cut",
    "list close",
    "heaps or pass state",
    "common draw",
    "mesh outside the batch",
    "other",
];

static FLUSH_TOTALS: [AtomicU64; 2 * CAUSES] = [const { AtomicU64::new(0) }; 2 * CAUSES];

thread_local! {
    static FLUSHES: Tally<{ 2 * CAUSES }> = const { Tally::new() };
}

/// Counts a batch of `items` draws recorded for `cause` (nothing for none).
#[inline]
pub(crate) fn flushed(cause: Cause, items: usize) {
    if !on() || items == 0 {
        return;
    }
    FLUSHES.with(|t| t.event(&FLUSH_TOTALS, &[(cause as usize, 1), (CAUSES + cause as usize, items as u64)]));
}

// ------------------------------------------------------------ stage_lists

/// What a call of `State::stage_lists` was made with, and whether it made a
/// list of its own.
#[derive(Default, Clone, PartialEq, Debug)]
pub(crate) struct Call {
    pub(crate) heaps: [usize; 2],
    pub(crate) heap: usize,
    pub(crate) list: u64,
    pub(crate) part: u64,
    pub(crate) live: u64,
    pub(crate) counts: [u64; 4],
    /// The plan's root slots and the table bound at each (0: none).
    pub(crate) tables: Vec<(u8, u64)>,
    /// The entries selected beside the named ones, of every table in order.
    pub(crate) picks: Vec<u32>,
    pub(crate) own: bool,
}

/// What `State::stand` had to do for a table's list: nothing, build it, or
/// work on it where it stood.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Stood {
    Idle,
    Built,
    Worked,
}

/// Why a call could not have been skipped whole: the first that holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Differs {
    First,
    List,
    Counts,
    Table,
    Picks,
    Own,
}

const DIFFERS: usize = 6;

const DIFFERS_NAMES: [&str; DIFFERS] =
    ["first time", "new list, part, live or heap", "counts moved", "table handle", "picks", "a list of its own"];

/// None: `now` is the call `before` made again, with no list of its own, and
/// could have been skipped.
pub(crate) fn differs(before: Option<&Call>, now: &Call) -> Option<Differs> {
    let Some(b) = before else { return Some(Differs::First) };
    if (b.heaps, b.heap, b.list, b.part, b.live) != (now.heaps, now.heap, now.list, now.part, now.live) {
        Some(Differs::List)
    } else if b.counts != now.counts {
        Some(Differs::Counts)
    } else if b.tables != now.tables {
        Some(Differs::Table)
    } else if b.picks != now.picks {
        Some(Differs::Picks)
    } else if now.own || b.own {
        Some(Differs::Own)
    } else {
        None
    }
}

// ------------------------------------------------------------ owed entries

/// Why an entry of a table's list is owed (`crate::draw`), kept by entry
/// while the census is on.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Why {
    /// Nothing told.
    #[default]
    Other,
    /// No stage has read it in this list.
    Unread,
    /// The last read of it gave no steady answer.
    Unsteady,
    /// The list's bits of the view's kind were emptied.
    Emptied,
    /// A write lock on a buffer object opened.
    Opened,
    /// A staged slot moved and the list's entries were taken again.
    Moved,
}

const WHYS: usize = 6;

/// Why a read of an owed entry gave no steady answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum NoAnswer {
    /// A staged view's steady answer for a slot the list has not named:
    /// nothing keeps it.
    #[default]
    Unnamed,
    /// `readable` had none, of the staged view, for none of the reasons
    /// below.
    Staged,
    /// `readable` had none, of the view the record names.
    Own,
    /// Of a staged view, what `readable` asks at every use: shaders' writes
    /// (an unordered view), a texture with no host copy, a view the title
    /// placed, an alias's copy, a depth texture; no texture and no buffer's
    /// copy (a ray-tracing structure).
    Writes,
    NoCopy,
    Placed,
    Alias,
    Depth,
    NoMemory,
}

const NO_ANSWERS: usize = 9;

/// The census's record of one entry.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct Due {
    why: Why,
    /// Reads in a row with no steady answer since the list was built.
    none: u8,
}

impl Due {
    /// An entry a walk found anew, left `owed`; `read`: the walk was for a
    /// stage that reads it.
    pub(crate) fn walked(owed: bool, read: bool) -> Due {
        let why = match (owed, read) {
            (false, _) => Why::Other,
            (true, false) => Why::Unread,
            (true, true) => Why::Unsteady,
        };
        Due { why, none: 0 }
    }

    /// An entry taken again as a staged slot moved, owed before or not
    /// (`was`).
    pub(crate) fn retaken(&mut self, was: bool, owed: bool, read: bool) {
        if !owed {
            *self = Due::default();
        } else if read {
            self.why = Why::Unsteady;
        } else if !was {
            self.why = Why::Moved;
        }
    }

    /// A count moved and made owed an entry that was not.
    pub(crate) fn undone(&mut self, why: Why) {
        self.why = why;
    }

    /// The owed entry is read: why it was owed, and with no steady answer
    /// the reads in a row so, this one counted (else 0).
    fn read(&mut self, steady: bool) -> (Why, u8) {
        let why = self.why;
        if steady {
            *self = Due::default();
        } else {
            self.why = Why::Unsteady;
            self.none = self.none.saturating_add(1);
        }
        (why, self.none)
    }
}

/// Places of [`OWED_TOTALS`]: reads of owed entries in standing lists and in
/// lists just built from the one before; by [`Why`]; of persistent and of
/// transient tables; with no steady answer by [`NoAnswer`], of persistent and
/// of transient ones; with none by the entry's kind (SRV, UAV, CBV, other);
/// of persistent ones, by the reads of that entry in a row with none.
const BY_WHY: usize = 2;
const BY_TABLE: usize = BY_WHY + WHYS;
const NONE_BY: usize = BY_TABLE + 2;
const NONE_KIND: usize = NONE_BY + 2 * NO_ANSWERS;
const NONE_ROW: usize = NONE_KIND + 4;
const OWED_PLACES: usize = NONE_ROW + 4;

static OWED_TOTALS: [AtomicU64; OWED_PLACES] = [const { AtomicU64::new(0) }; OWED_PLACES];

thread_local! {
    static OWED_READS: Tally<OWED_PLACES> = const { Tally::new() };
}

/// The place of an entry's reads in a row with no steady answer: the 1st,
/// the 2nd or 3rd, the 4th to the 15th, from the 16th on.
fn row_place(row: u8) -> usize {
    match row {
        0 | 1 => 0,
        2..=3 => 1,
        4..=15 => 2,
        _ => 3,
    }
}

/// The last call of each program's plan by this draw state, and the one
/// under way.
pub(crate) struct Calls {
    last: HashMap<usize, Call>,
    pub(crate) now: Call,
    /// Of the call under way: tables whose list stood with nothing to do,
    /// was built, or had work done on it.
    pub(crate) tables: [u64; 3],
    /// Of the call under way: the reads of owed entries, by the places of
    /// [`OWED_TOTALS`].
    owed: [u64; OWED_PLACES],
    /// Why the last read with no steady answer had none.
    pub(crate) no_answer: NoAnswer,
}

/// Places of [`STAGE_LISTS`]: calls, tables looked at, idle, built, worked,
/// skippable, skippable with work in `stand`, ended with no list, then one
/// for each [`Differs`].
const PLACES: usize = 8 + DIFFERS;

static STAGE_LISTS: [AtomicU64; PLACES] = [const { AtomicU64::new(0) }; PLACES];

thread_local! {
    static LISTS: Tally<PLACES> = const { Tally::new() };
}

// (By hand: arrays of more than 32 have no default.)
impl Default for Calls {
    fn default() -> Self {
        Calls {
            last: HashMap::new(),
            now: Call::default(),
            tables: [0; 3],
            owed: [0; OWED_PLACES],
            no_answer: NoAnswer::default(),
        }
    }
}

impl Calls {
    /// A call begins.
    pub(crate) fn begin(&mut self) {
        self.now.tables.clear();
        self.now.picks.clear();
        self.now.own = false;
        self.tables = [0; 3];
    }

    /// An owed entry, recorded as `due`, was read: of a `standing` list or
    /// of one just built, of a `persistent` table or a transient one, of
    /// `kind` (0 SRV, 1 UAV, 2 CBV, 3 other), with a `steady` answer or none
    /// (then [`Calls::no_answer`] says why).
    pub(crate) fn read_again(&mut self, due: &mut Due, standing: bool, persistent: bool, kind: usize, steady: bool) {
        let (why, row) = due.read(steady);
        let table = usize::from(!persistent);
        self.owed[usize::from(!standing)] += 1;
        self.owed[BY_WHY + why as usize] += 1;
        self.owed[BY_TABLE + table] += 1;
        if !steady {
            self.owed[NONE_BY + table * NO_ANSWERS + self.no_answer as usize] += 1;
            self.owed[NONE_KIND + kind.min(3)] += 1;
            if persistent {
                self.owed[NONE_ROW + row_place(row)] += 1;
            }
        }
    }

    /// The call of `plan` ends; `done`: it made its lists.
    pub(crate) fn end(&mut self, plan: usize, done: bool) {
        let [idle, built, worked] = self.tables;
        let looked = idle + built + worked;
        let mut adds = [(0, 1u64), (1, looked), (2, idle), (3, built), (4, worked), (5, 0), (6, 0), (7, 0), (8, 0)];
        if done {
            match differs(self.last.get(&plan), &self.now) {
                None => {
                    adds[5].1 = 1;
                    adds[6].1 = u64::from(built + worked > 0);
                }
                Some(why) => adds[8] = (8 + why as usize, 1),
            }
            let entry = self.last.entry(plan).or_default();
            std::mem::swap(entry, &mut self.now);
        } else {
            adds[7].1 = 1;
            self.last.remove(&plan);
        }
        LISTS.with(|t| t.event(&STAGE_LISTS, &adds));
        let owed = std::mem::replace(&mut self.owed, [0; OWED_PLACES]);
        if owed != [0; OWED_PLACES] {
            let adds: [(usize, u64); OWED_PLACES] = std::array::from_fn(|i| (i, owed[i]));
            OWED_READS.with(|t| t.event(&OWED_TOTALS, &adds));
        }
    }
}

// ----------------------------------------------------------------- report

/// The stages' part of a report, inside or outside "preparing".
fn stage_line(nanos: &[u64; STAGES], times: &[u64; STAGES], frames: f64) -> String {
    let mut order: Vec<usize> = (0..STAGES).filter(|&s| times[s] > 0 || nanos[s] > 0).collect();
    order.sort_by_key(|&s| std::cmp::Reverse(nanos[s]));
    order
        .iter()
        .map(|&s| format!("{} {:.2} ms ({:.0}x)", STAGE_NAMES[s], nanos[s] as f64 / 1e6 / frames, times[s] as f64 / frames))
        .collect::<Vec<_>>()
        .join("; ")
}

/// Logs what was summed since the last report over `frames` frames, and
/// zeroes it (nothing when off).
pub(crate) fn report(frames: f64) {
    if !on() || frames <= 0.0 {
        return;
    }
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Relaxed) {
        tracing::info!("cpu census: on (LARP_CPU_CENSUS); all figures a frame, all threads together");
    }
    let take = |kind: usize, inside: usize| std::array::from_fn::<u64, STAGES, _>(|s| STAGE_TOTALS[kind][inside][s].swap(0, Relaxed));
    let [out_nanos, in_nanos] = [take(0, 0), take(0, 1)];
    let [out_times, in_times] = [take(1, 0), take(1, 1)];
    let [us, submissions] = [0, 1].map(|i| PREPARING[i].swap(0, Relaxed));
    let preparing = us as f64 / 1e3 / frames;
    let waits = Stage::CardWait as usize;
    let summed = (in_nanos.iter().sum::<u64>() - in_nanos[waits]) as f64 / 1e6 / frames;
    let rest = preparing - summed;
    tracing::info!(
        "cpu census: inside preparing {preparing:.2} ms over {:.1} submissions: {}; rest {rest:.2} ms ({:.0}%)",
        submissions as f64 / frames,
        stage_line(&in_nanos, &in_times, frames),
        if preparing > 0.0 { rest * 100.0 / preparing } else { 0.0 }
    );
    tracing::info!("cpu census: outside preparing: {}", stage_line(&out_nanos, &out_times, frames));

    let flushes: [u64; 2 * CAUSES] = std::array::from_fn(|i| FLUSH_TOTALS[i].swap(0, Relaxed));
    let all: u64 = flushes[..CAUSES].iter().sum();
    let items: u64 = flushes[CAUSES..].iter().sum();
    let causes: Vec<String> = (0..CAUSES)
        .filter(|&c| flushes[c] > 0)
        .map(|c| {
            format!("{} {:.1} ({:.0} draws)", CAUSE_NAMES[c], flushes[c] as f64 / frames, flushes[CAUSES + c] as f64 / frames)
        })
        .collect();
    tracing::info!(
        "cpu census: mesh flushes with draws {:.1} ({:.0} draws): {}",
        all as f64 / frames,
        items as f64 / frames,
        causes.join("; ")
    );

    let l: [u64; PLACES] = std::array::from_fn(|i| STAGE_LISTS[i].swap(0, Relaxed));
    let per = |i: usize| l[i] as f64 / frames;
    let share = |i: usize| if l[0] > 0 { l[i] as f64 * 100.0 / l[0] as f64 } else { 0.0 };
    let why: Vec<String> = (0..DIFFERS)
        .map(|d| format!("{} {:.0}", DIFFERS_NAMES[d], per(8 + d)))
        .collect();
    tracing::info!(
        "cpu census: stage_lists calls {:.0}, tables {:.0} (nothing to do {:.0}, built {:.0}, worked {:.0}), \
         skippable whole {:.0} ({:.0}%, {:.0} of them with work in stand), ended with no list {:.0}; not skippable, first reason: {}",
        per(0),
        per(1),
        per(2),
        per(3),
        per(4),
        per(5),
        share(5),
        per(6),
        per(7),
        why.join(", ")
    );

    let o: [u64; OWED_PLACES] = std::array::from_fn(|i| OWED_TOTALS[i].swap(0, Relaxed));
    let per = |i: usize| o[i] as f64 / frames;
    let sum = |from: usize, n: usize| o[from..from + n].iter().sum::<u64>() as f64 / frames;
    let why = |w: Why| per(BY_WHY + w as usize);
    tracing::info!(
        "cpu census: owed entries read {:.0} (in standing lists {:.0}, in lists just built from the one before {:.0}); \
         why owed: never read before in the list {:.0}, no steady answer at the read before {:.0}, a count moved {:.0} \
         (view bits emptied {:.0}, buffer object lock opened {:.0}, staged slot moved {:.0}), other {:.0}; the reasons \
         add to {:.0}",
        sum(0, 2),
        per(0),
        per(1),
        why(Why::Unread),
        why(Why::Unsteady),
        why(Why::Emptied) + why(Why::Opened) + why(Why::Moved),
        why(Why::Emptied),
        why(Why::Opened),
        why(Why::Moved),
        why(Why::Other),
        sum(BY_WHY, WHYS)
    );
    let none = |table: usize| {
        let at = NONE_BY + table * NO_ANSWERS;
        format!(
            "{:.0} of {:.0} reads (slot not named {:.0}, record's view {:.0}; staged view: written {:.0}, no host \
             copy {:.0}, placed {:.0}, alias {:.0}, depth {:.0}, no memory {:.0}, else {:.0})",
            sum(at, NO_ANSWERS),
            per(BY_TABLE + table),
            per(at + NoAnswer::Unnamed as usize),
            per(at + NoAnswer::Own as usize),
            per(at + NoAnswer::Writes as usize),
            per(at + NoAnswer::NoCopy as usize),
            per(at + NoAnswer::Placed as usize),
            per(at + NoAnswer::Alias as usize),
            per(at + NoAnswer::Depth as usize),
            per(at + NoAnswer::NoMemory as usize),
            per(at + NoAnswer::Staged as usize)
        )
    };
    tracing::info!(
        "cpu census: owed entries read with no steady answer (still owed): persistent {}; transient {}; by the \
         entry's kind SRV {:.0}, UAV {:.0}, CBV {:.0}, other {:.0}; persistent ones by the reads of that entry in a \
         row with none while its list stood: 1st {:.0}, 2nd-3rd {:.0}, 4th-15th {:.0}, 16th on {:.0}",
        none(0),
        none(1),
        per(NONE_KIND),
        per(NONE_KIND + 1),
        per(NONE_KIND + 2),
        per(NONE_KIND + 3),
        per(NONE_ROW),
        per(NONE_ROW + 1),
        per(NONE_ROW + 2),
        per(NONE_ROW + 3)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threads_add_their_tallies_to_the_totals_together() {
        static TOTALS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
        let threads: Vec<_> = (0..4)
            .map(|_| {
                std::thread::spawn(|| {
                    let tally = Tally::<2>::new();
                    for _ in 0..TOGETHER * 3 + 5 {
                        tally.event(&TOTALS, &[(0, 1), (1, 3)]);
                    }
                    assert_eq!((tally.cells[0].get(), tally.events.get()), (5, 5));
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        let n = u64::from(TOGETHER) * 3 * 4;
        assert_eq!([TOTALS[0].load(Relaxed), TOTALS[1].load(Relaxed)], [n, 3 * n]);
    }

    /// A stage inside another is taken out of it, by where "preparing" is.
    #[test]
    fn stages_are_timed_alone() {
        let t = Instant::now();
        let at = |ms: u64| t + std::time::Duration::from_millis(ms);
        let mut s = Stack::new();
        assert!(s.enter(Stage::Sweep, at(0)));
        s.to(Stage::Lock, || at(2));
        s.charge(at(3));
        s.inside = true;
        s.to(Stage::StepCopy, || at(4));
        assert!(s.enter(Stage::FlushAll, at(6)));
        assert!(!s.exit(at(11)));
        s.to(Stage::StepCopy, || unreachable!("the same stage reads no clock"));
        assert!(s.exit(at(14)));
        let ms = |inside: usize, stage: Stage| s.nanos[inside][stage as usize] / 1_000_000;
        assert_eq!([ms(0, Stage::Sweep), ms(0, Stage::Lock), ms(1, Stage::Lock)], [2, 1, 1]);
        assert_eq!([ms(1, Stage::StepCopy), ms(1, Stage::FlushAll)], [5, 5]);
        assert_eq!(s.times[1][Stage::StepCopy as usize], 2);
        assert_eq!(STAGE_NAMES.len(), Stage::Recycle as usize + 1);
        assert_eq!(CAUSE_NAMES.len(), Cause::Other as usize + 1);
    }

    /// Every read of an owed entry has one reason, and every one with no
    /// steady answer one cause.
    #[test]
    fn owed_reads_are_told_apart() {
        let mut c = Calls::default();
        // Built for a stage that does not read it, then read with no answer
        // three times, then with one.
        let mut due = Due::walked(true, false);
        c.no_answer = NoAnswer::Staged;
        for _ in 0..3 {
            c.read_again(&mut due, true, true, 1, false);
        }
        c.read_again(&mut due, true, true, 1, true);
        assert_eq!(due, Due::default());
        // Bits emptied; a lock opened; a slot moved; nothing told.
        due.undone(Why::Emptied);
        c.read_again(&mut due, false, false, 0, true);
        due.undone(Why::Opened);
        c.read_again(&mut due, true, false, 0, true);
        due.retaken(false, true, false);
        c.read_again(&mut due, true, false, 0, true);
        c.no_answer = NoAnswer::Own;
        c.read_again(&mut due, true, false, 9, false);
        let whys = &c.owed[BY_WHY..BY_WHY + WHYS];
        let by = |w: Why| whys[w as usize];
        assert_eq!([by(Why::Unread), by(Why::Unsteady), by(Why::Emptied), by(Why::Opened)], [1, 3, 1, 1]);
        assert_eq!([by(Why::Moved), by(Why::Other)], [1, 1]);
        assert_eq!(c.owed[0] + c.owed[1], whys.iter().sum::<u64>());
        assert_eq!([c.owed[0], c.owed[1]], [7, 1]);
        assert_eq!(c.owed[BY_TABLE..NONE_BY], [4, 4]);
        let (persistent, transient) = c.owed[NONE_BY..NONE_KIND].split_at(NO_ANSWERS);
        assert_eq!((persistent[NoAnswer::Staged as usize], persistent.iter().sum::<u64>()), (3, 3));
        assert_eq!((transient[NoAnswer::Own as usize], transient.iter().sum::<u64>()), (1, 1));
        assert_eq!(NoAnswer::NoMemory as usize + 1, NO_ANSWERS);
        assert_eq!(c.owed[NONE_KIND..NONE_ROW], [0, 3, 0, 1]);
        assert_eq!(c.owed[NONE_ROW..], [1, 2, 0, 0]);
        assert_eq!([row_place(3), row_place(4), row_place(16)], [1, 2, 3]);
        // What a walk or a retake leaves.
        assert_eq!(Due::walked(false, true), Due::default());
        assert_eq!(Due::walked(true, true).why, Why::Unsteady);
        let mut owed = Due::walked(true, false);
        owed.retaken(true, true, false);
        assert_eq!(owed.why, Why::Unread);
        owed.retaken(true, false, false);
        assert_eq!(owed, Due::default());
    }

    #[test]
    fn the_first_difference_is_the_reason() {
        let base = Call {
            heaps: [1, 2],
            heap: 3,
            list: 4,
            part: 5,
            live: 6,
            counts: [1, 2, 3, 4],
            tables: vec![(0, 0x100), (2, 0x200)],
            picks: vec![7],
            own: false,
        };
        assert_eq!(differs(None, &base), Some(Differs::First));
        assert_eq!(differs(Some(&base), &base), None);
        let changed = |f: &dyn Fn(&mut Call)| {
            let mut now = base.clone();
            f(&mut now);
            differs(Some(&base), &now)
        };
        assert_eq!(changed(&|c| c.live = 9), Some(Differs::List));
        assert_eq!(changed(&|c| c.heaps = [1, 9]), Some(Differs::List));
        assert_eq!(changed(&|c| (c.counts[2], c.picks) = (9, vec![])), Some(Differs::Counts));
        assert_eq!(changed(&|c| (c.tables[1].1, c.picks) = (0x300, vec![])), Some(Differs::Table));
        assert_eq!(changed(&|c| c.picks = vec![8]), Some(Differs::Picks));
        assert_eq!(changed(&|c| c.own = true), Some(Differs::Own));
        assert_eq!(DIFFERS_NAMES.len(), Differs::Own as usize + 1);
    }
}
