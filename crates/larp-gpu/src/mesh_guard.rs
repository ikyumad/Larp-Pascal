//! Keeps the linear index arena of the fast mesh draws (`mesh_emu`, `LARP_MESH_ARENA`)
//! from losing geometry. The card allocates in it, and a draw that no longer fits is cut
//! without a word, so `INIT_ARENA` keeps, behind each bank's cursor, the most a batch asked
//! for and how many batches asked for more than there is. The CPU reads both back every few
//! flushes: when batches overflowed, the next ones take half as many draws (at
//! `MIN_DRAWS` even the largest draws fit) and the log says so.
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::Instant;

use windows::Win32::Graphics::Direct3D12::*;

use crate::host::Host;
use crate::mesh_emu::{ARENA_CURSOR_OFFSET, transition};

/// What `INIT_ARENA` keeps behind the cursor: cursor, most indices asked for, overflowed batches.
const STATS_BYTES: u64 = 16;
const COPY_EVERY: u32 = 32;
/// Batches already recorded still arrive for a moment after a cut: not a new overflow.
const SETTLE_MS: u64 = 1000;
/// Four draws of at most 4 MiB and the direct half fill a 32 MiB bank.
const MIN_DRAWS: usize = 4;

struct Guard {
    back: ID3D12Resource,
    mapped: usize,
    arena_indices: u32,
}

static GUARD: OnceLock<Option<Guard>> = OnceLock::new();
static FLUSHES: AtomicU32 = AtomicU32::new(0);
static STATE: State = State { seen: AtomicU32::new(0), halvings: AtomicU32::new(0), cut_at: AtomicU64::new(0) };

struct State {
    seen: AtomicU32,
    halvings: AtomicU32,
    /// Milliseconds since the start, plus one; 0: never cut.
    cut_at: AtomicU64,
}

impl State {
    /// Takes in the overflow count read at `now` ms; true when it cuts the batches.
    fn note(&self, overflows: u32, now: u64) -> bool {
        let seen = self.seen.swap(overflows, Ordering::Relaxed);
        if overflows <= seen {
            return false;
        }
        let cut_at = self.cut_at.load(Ordering::Relaxed);
        if cut_at != 0 && now < cut_at - 1 + SETTLE_MS {
            return false;
        }
        // One recording thread cuts, not each that read the same count.
        if self.cut_at.compare_exchange(cut_at, now + 1, Ordering::Relaxed, Ordering::Relaxed).is_err() {
            return false;
        }
        self.halvings.fetch_add(1, Ordering::Relaxed);
        true
    }

    fn limit(&self, base: usize) -> usize {
        (base >> self.halvings.load(Ordering::Relaxed).min(16)).max(MIN_DRAWS.min(base))
    }
}

fn now_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

pub(crate) fn create(h: &Host, arena_indices: u32) {
    GUARD.get_or_init(|| {
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: STATS_BYTES * 2,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        };
        let mut back: Option<ID3D12Resource> = None;
        let mut mapped = std::ptr::null_mut();
        // SAFETY: valid descriptions; mapped for as long as the buffer lives (the process).
        unsafe {
            h.device
                .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COPY_DEST, None, &mut back)
                .ok()?;
            back.as_ref()?.Map(0, None, Some(&mut mapped)).ok()?;
        }
        Some(Guard { back: back?, mapped: mapped as usize, arena_indices })
    });
}

impl Guard {
    /// (most indices a batch asked for, overflowed batches), over both banks.
    fn stats(&self) -> (u32, u32) {
        // SAFETY: mapped for the process; each word is read whole.
        let word = |i: usize| unsafe { std::ptr::read_volatile((self.mapped as *const u32).add(i)) };
        (word(1).max(word(5)), word(2).wrapping_add(word(6)))
    }
}

/// How many draws the next batch may take, of `base`.
pub(crate) fn limit(base: usize) -> usize {
    STATE.limit(base)
}

/// At the end of a flush that used `bank`, whose `hdr` is in the indirect-argument state.
pub(crate) fn after_flush(l: &ID3D12GraphicsCommandList, hdr: &ID3D12Resource, bank: usize) {
    let Some(Some(g)) = GUARD.get() else { return };
    let n = FLUSHES.fetch_add(1, Ordering::Relaxed);
    // Both banks take their turn: batches alternate between them.
    if n % COPY_EVERY > 1 {
        return;
    }
    let (peak, overflows) = g.stats();
    if STATE.note(overflows, now_ms()) {
        tracing::warn!(
            overflows,
            peak_mb = u64::from(peak) * 4 >> 20,
            arena_mb = u64::from(g.arena_indices) * 4 >> 20,
            limit = limit(crate::mesh_emu::ARENA_MAX_DRAWS),
            "mesh arena: a batch asked for more than the arena holds; batches cut in half"
        );
    }
    transition(l, hdr, D3D12_RESOURCE_STATE_INDIRECT_ARGUMENT, D3D12_RESOURCE_STATE_COPY_SOURCE);
    // SAFETY: both buffers live for the process and hold the range.
    unsafe { l.CopyBufferRegion(&g.back, bank as u64 * STATS_BYTES, hdr, ARENA_CURSOR_OFFSET, STATS_BYTES) };
    transition(l, hdr, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_INDIRECT_ARGUMENT);
}

/// Beside `mesh_emu::report`'s line.
pub(crate) fn report() {
    let Some(Some(g)) = GUARD.get() else { return };
    let (peak, overflows) = g.stats();
    tracing::info!(
        "mesh_arena: peak {:.1} of {} MB asked for by one batch since the start, {overflows} batches over, batches cut {} times",
        f64::from(peak) * 4.0 / f64::from(1 << 20),
        u64::from(g.arena_indices) * 4 >> 20,
        STATE.halvings.load(Ordering::Relaxed),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overflowing_batches_are_halved_once_per_settled_second() {
        let s = State { seen: AtomicU32::new(0), halvings: AtomicU32::new(0), cut_at: AtomicU64::new(0) };
        assert_eq!(s.limit(256), 256);
        assert!(!s.note(0, 0));
        assert!(s.note(1, 0), "the first overflow cuts, at the first millisecond too");
        assert_eq!(s.limit(256), 128);
        assert!(!s.note(5, 999), "batches recorded before the cut");
        assert!(!s.note(5, 2000), "nothing new");
        assert!(s.note(6, 2000));
        assert_eq!(s.limit(256), 64);
        for i in 0..40 {
            s.note(7 + i, 4000 + u64::from(i) * SETTLE_MS);
        }
        assert_eq!(s.limit(256), MIN_DRAWS);
        assert_eq!(s.limit(1), 1);
    }
}
