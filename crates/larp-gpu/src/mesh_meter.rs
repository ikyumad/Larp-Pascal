//! `LARP_MESH_METER=1` (diagnostic, off by default): how much of a mesh-emulation
//! slot the title's draws really need, so the pool can be sized from numbers.
//!
//! The group count of an indirect draw exists only on the card, so `PREP_FAST_BATCH`
//! counts it there (built with `METER`) into one small buffer; every few flushes the
//! buffer is copied to memory the CPU reads, and the 5 s report logs the totals.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use windows::Win32::Graphics::Direct3D12::*;

use crate::host::Host;

/// Classes: fast (index bytes, power-of-two buckets), regular and jumbo slow
/// slots (sixteenths of the slot's group capacity).
const CLASSES: usize = 3;
const BUCKETS: usize = 16;
/// Per class: the buckets, then draws, largest need, draws past the capacity, empty draws.
const WORDS: usize = CLASSES * (BUCKETS + 4);
pub(crate) const BYTES: u64 = (WORDS * 4) as u64;
/// One flush in this many copies the totals out.
const COPY_EVERY: u32 = 64;

pub(crate) struct Meter {
    counts: ID3D12Resource,
    pub(crate) counts_va: u64,
    back: ID3D12Resource,
    mapped: usize,
    flushes: AtomicU32,
}

static METER: OnceLock<Option<Meter>> = OnceLock::new();
/// Direct draws in fast slots, whose group count the CPU knows; same buckets.
static DIRECT: [AtomicU64; BUCKETS] = [const { AtomicU64::new(0) }; BUCKETS];

pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LARP_MESH_METER").is_some_and(|v| v == "1"))
}

pub(crate) fn meter() -> Option<&'static Meter> {
    METER.get()?.as_ref()
}

/// Makes the buffers; false (and the ordinary pipeline is used) when off or refused.
pub(crate) fn create(h: &Host) -> bool {
    on() && METER.get_or_init(|| make(h)).is_some()
}

fn make(h: &Host) -> Option<Meter> {
    let counts = h.uav_buffer_now(BYTES)?;
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() };
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: BYTES,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    let mut back: Option<ID3D12Resource> = None;
    let mut mapped = std::ptr::null_mut();
    // SAFETY: valid descriptions; the buffer stays mapped for as long as it lives (the process).
    let counts_va = unsafe {
        h.device
            .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COPY_DEST, None, &mut back)
            .ok()?;
        back.as_ref()?.Map(0, None, Some(&mut mapped)).ok()?;
        counts.GetGPUVirtualAddress()
    };
    tracing::info!("mesh meter on (LARP_MESH_METER=1)");
    Some(Meter { counts, counts_va, back: back?, mapped: mapped as usize, flushes: AtomicU32::new(0) })
}

/// The bucket of `bytes`: 0 up to 1 KiB, then one per doubling, the last open-ended.
/// `PREP_FAST_BATCH` computes the same.
pub(crate) fn bucket(bytes: u64) -> usize {
    (bytes.max(1).next_power_of_two().ilog2().saturating_sub(10) as usize).min(BUCKETS - 1)
}

pub(crate) fn note_direct(groups: u32, max_primitives: u32) {
    if on() {
        DIRECT[bucket(u64::from(groups) * u64::from(max_primitives) * 12)].fetch_add(1, Ordering::Relaxed);
    }
}

impl Meter {
    /// After the counting dispatches of a flush, on the same list (which left
    /// `counts` in the unordered-access state).
    pub(crate) fn copy_out(&self, l: &ID3D12GraphicsCommandList) {
        if self.flushes.fetch_add(1, Ordering::Relaxed) % COPY_EVERY != 0 {
            return;
        }
        crate::mesh_emu::transition(l, &self.counts, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_SOURCE);
        // SAFETY: both buffers hold `BYTES` and live for the process.
        unsafe { l.CopyBufferRegion(&self.back, 0, &self.counts, 0, BYTES) };
        crate::mesh_emu::transition(l, &self.counts, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
    }

    fn totals(&self) -> [u32; WORDS] {
        // SAFETY: mapped for the process; a copy under way can only tear between words.
        std::array::from_fn(|i| unsafe { std::ptr::read_volatile((self.mapped as *const u32).add(i)) })
    }
}

/// Totals since the start (not per interval), beside `mesh_emu::report`'s line.
pub(crate) fn report() {
    let Some(m) = meter() else { return };
    let t = m.totals();
    for (class, name) in ["fast_kb_log2", "regular_16ths", "jumbo_16ths"].iter().enumerate() {
        let w = &t[class * (BUCKETS + 4)..][..BUCKETS + 4];
        let (n, max, over, empty) = (w[BUCKETS], w[BUCKETS + 1], w[BUCKETS + 2], w[BUCKETS + 3]);
        tracing::info!("mesh_meter {name}: draws={n} max={max} over={over} empty={empty} buckets={:?}", &w[..BUCKETS]);
    }
    let direct: Vec<u64> = DIRECT.iter().map(|d| d.load(Ordering::Relaxed)).collect();
    tracing::info!("mesh_meter direct_kb_log2: buckets={direct:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buckets_double_from_one_kib() {
        assert_eq!([0, 1024, 1025, 2048, 2049].map(bucket), [0, 0, 1, 1, 2]);
        assert_eq!(bucket(256 << 10), 8);
        assert_eq!(bucket(4 << 20), 12);
        assert_eq!(bucket((4 << 20) + 1), 13);
        assert_eq!(bucket(u64::from(u32::MAX)), BUCKETS - 1);
    }
}
