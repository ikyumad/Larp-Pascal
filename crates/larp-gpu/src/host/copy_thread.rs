//! `LARP_COPY_FAST` (on unless `0`/`off`): the copy queue's calls are made by
//! a thread of their own, so that the submitting thread does not record the
//! copies ([`super::Host::copy_send_refs`]): about 0.45 us a
//! `CopyBufferRegion` in the GTX 1060's driver, some 10,000 of them a frame in
//! a street scene.
//!
//! With it on, every call on the copy queue (its lists, its fence's signal,
//! its wait for the tile mappings) goes through the one thread, in the order
//! posted under the submission lock. A host queue's wait for the copy fence
//! may be put before the signal it is for, which D3D12 allows.

use super::{CopyClass, CopyRef};
use std::sync::OnceLock;
use std::sync::mpsc::{Sender, channel};
use windows::Win32::Graphics::Direct3D12::ID3D12Resource;
use windows::core::Interface;

struct Item {
    to: u32,
    from: u32,
    offset: u64,
    at: u64,
    len: u64,
    class: CopyClass,
}

/// A send's copies, owned: the buffers they name (each held until the thread
/// has recorded them) and, per copy, in order, its places among them.
pub(super) struct Packed<B> {
    buffers: Vec<B>,
    items: Vec<Item>,
}

impl<B: Clone> Packed<B> {
    /// `copies` as `(to, from, offset, at, len, class)`; `same`: whether two
    /// are one buffer.
    pub(super) fn new<'a>(
        copies: impl ExactSizeIterator<Item = (&'a B, &'a B, u64, u64, u64, CopyClass)>,
        same: impl Fn(&B, &B) -> bool,
    ) -> Self
    where
        B: 'a,
    {
        let mut buffers: Vec<B> = Vec::new();
        // The places last found: a send's copies mostly go between the same two.
        let (mut to_last, mut from_last) = (0u32, 0u32);
        let mut place = |buffer: &B, last: u32| {
            if buffers.get(last as usize).is_some_and(|b| same(b, buffer)) {
                return last;
            }
            let found = buffers.iter().rposition(|b| same(b, buffer)).unwrap_or_else(|| {
                buffers.push(buffer.clone());
                buffers.len() - 1
            });
            found as u32
        };
        let mut items = Vec::with_capacity(copies.len());
        for (to, from, offset, at, len, class) in copies {
            to_last = place(to, to_last);
            from_last = place(from, from_last);
            items.push(Item { to: to_last, from: from_last, offset, at, len, class });
        }
        Packed { buffers, items }
    }

    pub(super) fn copies(&self) -> impl ExactSizeIterator<Item = (&B, &B, u64, u64, u64, CopyClass)> {
        self.items.iter().map(|i| (&self.buffers[i.to as usize], &self.buffers[i.from as usize], i.offset, i.at, i.len, i.class))
    }
}

/// What the thread does on the copy queue.
pub(super) enum Work<B> {
    /// [`super::Host::copy_record`] of submission `.0`'s copies.
    Send(u64, Packed<B>),
    /// The copy fence's signal at `.0`.
    Signal(u64),
    /// The queue's wait for the tile mappings' fence at `.0`.
    WaitTiles(u64),
}

pub(super) struct Posted(Work<ID3D12Resource>);

// SAFETY: D3D12 resources are free-threaded.
unsafe impl Send for Posted {}

static THREAD: OnceLock<Option<Sender<Posted>>> = OnceLock::new();

/// The thread's queue, the thread started the first time: `None` with
/// `LARP_COPY_FAST=0` or where no thread started, and then the callers make
/// the calls themselves, for the whole run.
pub(super) fn thread() -> Option<&'static Sender<Posted>> {
    THREAD
        .get_or_init(|| {
            if !crate::perf_flags::copy_fast() {
                return None;
            }
            let (tx, rx) = channel::<Posted>();
            let started = std::thread::Builder::new().name("larp-copies".into()).spawn(move || {
                for Posted(work) in rx {
                    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(work))).is_err() {
                        super::fail(format_args!("the copy thread panicked"));
                    }
                }
            });
            match started {
                Ok(_) => Some(tx),
                Err(e) => {
                    tracing::warn!(error = %e, "copy queue: no thread of its own");
                    None
                }
            }
        })
        .as_ref()
}

fn run(work: Work<ID3D12Resource>) {
    let Some(host) = super::host() else {
        super::fail(format_args!("the copy thread has no host"));
    };
    match work {
        Work::Send(number, packed) => {
            let copies: Vec<CopyRef<'_>> = packed
                .copies()
                .map(|(to, from, offset, at, len, class)| CopyRef { class, to, from, offset, at, len })
                .collect();
            host.copy_record(number, &copies);
        }
        Work::Signal(value) => host.copy_signal(value),
        Work::WaitTiles(value) => host.copy_wait_tiles(value),
    }
}

pub(super) fn post(to: &Sender<Posted>, work: Work<ID3D12Resource>) {
    if to.send(Posted(work)).is_err() {
        super::fail(format_args!("the copy thread is gone"));
    }
}

/// [`Work::Send`] of `copies`.
pub(super) fn send(to: &Sender<Posted>, number: u64, copies: &[CopyRef<'_>]) {
    let packed = Packed::new(
        copies.iter().map(|c| (c.to, c.from, c.offset, c.at, c.len, c.class)),
        |a: &ID3D12Resource, b| a.as_raw() == b.as_raw(),
    );
    post(to, Work::Send(number, packed));
}

#[cfg(test)]
mod tests {
    use super::super::{CopyUp, Host, copy_stream};
    use super::*;
    use std::sync::atomic::Ordering;
    use std::time::Instant;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Graphics::Direct3D12::*;

    /// A copy as the tests keep it: `(to, from, offset, at, len, class)`.
    type Copy_ = (usize, usize, u64, u64, u64, CopyClass);

    const BUFFERS: usize = 3;
    const SPACE: u64 = 2048;

    fn random(seed: &mut u64, below: u64) -> u64 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (*seed >> 33) % below
    }

    /// Sends of copies: overlapping, out of order, some ascending runs.
    fn sends(seed: &mut u64, trial: u64) -> Vec<Vec<Copy_>> {
        let classes = [CopyClass::Heap, CopyClass::Object, CopyClass::Taken, CopyClass::Pieces];
        (0..1 + random(seed, 6))
            .map(|_| {
                let mut next = 0u64;
                (0..1 + random(seed, 90))
                    .map(|_| {
                        let len = 1 + random(seed, 64);
                        let at = if trial % 3 == 0 {
                            // Ascending and apart, or touching.
                            let at = next % (SPACE - 64);
                            next += len + random(seed, 2) * 8;
                            at
                        } else {
                            random(seed, SPACE - 64)
                        };
                        (
                            random(seed, BUFFERS as u64) as usize,
                            random(seed, BUFFERS as u64) as usize,
                            random(seed, SPACE - 64),
                            at,
                            len,
                            classes[random(seed, 4) as usize],
                        )
                    })
                    .collect()
            })
            .collect()
    }

    /// The runs `Host::copy_record` makes of `copies`, applied to memory,
    /// each run's copies backwards where `backwards` (no two share a byte).
    fn apply(dest: &mut [Vec<u8>], source: &[Vec<u8>], copies: &[Copy_], batch: bool, backwards: bool) {
        let info = |i: usize| {
            let c = copies[i];
            (c.0, c.1, c.3, c.2, c.4, c.5 as usize)
        };
        let mut runs = copy_stream::prepare(copies.len(), info, || {
            super::super::copy_runs_core(copies.len(), |i| (copies[i].0, copies[i].3, copies[i].4))
        });
        for k in 0..runs.len() {
            let mut ops = Vec::new();
            runs.emit(k, info, batch, |i, len| ops.push((i, len)));
            if backwards {
                ops.reverse();
            }
            for (i, len) in ops {
                let (to, from, offset, at, ..) = copies[i];
                let (at, offset, len) = (at as usize, offset as usize, len as usize);
                dest[to][at..at + len].copy_from_slice(&source[from][offset..offset + len]);
            }
        }
    }

    #[test]
    fn copies_packed_for_the_thread_leave_the_same_bytes() {
        let mut seed = 77u64;
        for trial in 0..3000u64 {
            let source: Vec<Vec<u8>> =
                (0..BUFFERS).map(|_| (0..SPACE).map(|_| random(&mut seed, 256) as u8).collect()).collect();
            let sends = sends(&mut seed, trial);
            let blank = vec![vec![0u8; SPACE as usize]; BUFFERS];
            // Each copy where it was asked, one after another.
            let mut wanted = blank.clone();
            for &(to, from, offset, at, len, _) in sends.iter().flatten() {
                let (at, offset, len) = (at as usize, offset as usize, len as usize);
                wanted[to][at..at + len].copy_from_slice(&source[from][offset..offset + len]);
            }
            let batch = trial % 2 == 0;
            let mut before = blank.clone();
            for copies in &sends {
                apply(&mut before, &source, copies, batch, false);
            }
            // Packed, through a channel, on another thread.
            let (tx, rx) = channel::<Work<usize>>();
            let after = std::thread::scope(|scope| {
                let after = scope.spawn(|| {
                    let mut dest = blank.clone();
                    let mut signals = 0;
                    for work in rx {
                        match work {
                            Work::Send(number, packed) => {
                                assert_eq!(number, signals, "a send past its signal");
                                assert!(packed.buffers.len() <= BUFFERS);
                                let copies: Vec<Copy_> =
                                    packed.copies().map(|(&to, &from, o, a, l, c)| (to, from, o, a, l, c)).collect();
                                apply(&mut dest, &source, &copies, batch, true);
                            }
                            Work::Signal(value) => {
                                assert_eq!(value, signals + 1);
                                signals = value;
                            }
                            Work::WaitTiles(_) => unreachable!(),
                        }
                    }
                    assert_eq!(signals, sends.len() as u64);
                    dest
                });
                for (n, copies) in sends.iter().enumerate() {
                    let packed = Packed::new(
                        copies.iter().map(|c| (&c.0, &c.1, c.2, c.3, c.4, c.5)),
                        |a: &usize, b| a == b,
                    );
                    tx.send(Work::Send(n as u64, packed)).unwrap();
                    tx.send(Work::Signal(n as u64 + 1)).unwrap();
                }
                drop(tx);
                after.join().unwrap()
            });
            assert!(before == wanted, "trial {trial}: the runs");
            assert!(after == wanted, "trial {trial}: the thread");
        }
    }

    fn buffer(host: &Host, kind: D3D12_HEAP_TYPE, size: u64) -> ID3D12Resource {
        let heap = D3D12_HEAP_PROPERTIES { Type: kind, ..Default::default() };
        let desc = crate::uploadheaps::buffer_desc(size, false);
        let state = if kind == D3D12_HEAP_TYPE_READBACK { D3D12_RESOURCE_STATE_COPY_DEST } else { D3D12_RESOURCE_STATE_COMMON };
        let mut buffer: Option<ID3D12Resource> = None;
        // SAFETY: plain creation.
        unsafe { host.device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, state, None, &mut buffer) }.unwrap();
        buffer.unwrap()
    }

    /// Signals the copy fence behind what was sent and waits for it.
    fn drain(host: &Host) {
        host.signal_copies();
        let value = host.copy_sent.load(Ordering::Acquire);
        // SAFETY: blocks until the copy queue got there.
        unsafe { host.copy_fence.SetEventOnCompletion(value, HANDLE::default()) }.unwrap();
    }

    fn copy_ups(to: &[ID3D12Resource], from: &[ID3D12Resource], copies: &[Copy_]) -> Vec<CopyUp> {
        copies
            .iter()
            .map(|&(t, f, offset, at, len, class)| CopyUp { class, to: to[t].clone(), from: from[f].clone(), offset, at, len })
            .collect()
    }

    fn refs(copies: &[CopyUp]) -> Vec<CopyRef<'_>> {
        copies.iter().map(|c| CopyRef { class: c.class, to: &c.to, from: &c.from, offset: c.offset, at: c.at, len: c.len }).collect()
    }

    #[test]
    #[ignore = "requires a D3D12 device"]
    fn the_copy_thread_leaves_the_bytes_the_submitting_thread_would() {
        let host = super::super::host().expect("a D3D12 device");
        assert!(thread().is_some(), "run with LARP_COPY_FAST unset");
        let mut seed = 5u64;
        let mut bytes = Vec::new();
        let source: Vec<ID3D12Resource> = (0..BUFFERS)
            .map(|_| {
                let (upload, data) = host.upload_buffer(crate::hostmem::Pool::Streamed, SPACE).unwrap();
                let fill: Vec<u8> = (0..SPACE).map(|_| random(&mut seed, 256) as u8).collect();
                // SAFETY: a mapped upload buffer of `SPACE` bytes.
                unsafe { std::ptr::copy_nonoverlapping(fill.as_ptr(), data, fill.len()) };
                bytes.push(fill);
                upload
            })
            .collect();
        let card = || -> Vec<ID3D12Resource> { (0..BUFFERS).map(|_| buffer(host, D3D12_HEAP_TYPE_DEFAULT, SPACE)).collect() };
        let (by_thread, by_caller) = (card(), card());
        let mut wanted = vec![vec![0u8; SPACE as usize]; BUFFERS];
        // All of one value first, so that both start alike.
        let zero: Vec<Copy_> = (0..BUFFERS).map(|b| (b, 0, 0, 0, SPACE, CopyClass::Heap)).collect();
        let all = [zero].into_iter().chain((0..300).flat_map(|trial| sends(&mut seed, trial)));
        let mut n = 0;
        for copies in all {
            for &(to, from, offset, at, len, _) in &copies {
                let (at, offset, len) = (at as usize, offset as usize, len as usize);
                wanted[to][at..at + len].copy_from_slice(&bytes[from][offset..offset + len]);
            }
            // Lists kept for a submission that never finishes: none is reset in flight.
            let number = u64::MAX - 1;
            host.copy_send_refs(number, &refs(&copy_ups(&by_thread, &source, &copies)));
            host.signal_copies();
            host.copy_record(number, &refs(&copy_ups(&by_caller, &source, &copies)));
            // Before the next send's copies from the thread.
            super::super::COPIES_UNSIGNALLED.store(true, Ordering::Relaxed);
            drain(host);
            n += copies.len();
        }
        let back = buffer(host, D3D12_HEAP_TYPE_READBACK, 2 * SPACE * BUFFERS as u64);
        let (lease, list) = host.copy_list().unwrap();
        // SAFETY: an open list of ours, live buffers, everything before drained.
        unsafe {
            for (i, b) in by_thread.iter().chain(&by_caller).enumerate() {
                list.CopyBufferRegion(&back, i as u64 * SPACE, b, 0, SPACE);
            }
            list.Close().unwrap();
            host.copy_queue.ExecuteCommandLists(&[Some(windows::core::Interface::cast(&list).unwrap())]);
        }
        super::super::keep_copy(u64::MAX - 1, (lease, list));
        super::super::COPIES_UNSIGNALLED.store(true, Ordering::Relaxed);
        drain(host);
        let mut data = std::ptr::null_mut();
        // SAFETY: a readback buffer the queue has finished writing.
        let read = unsafe {
            back.Map(0, None, Some(&mut data)).unwrap();
            std::slice::from_raw_parts(data as *const u8, 2 * SPACE as usize * BUFFERS)
        };
        let wanted = wanted.concat();
        assert!(read[..wanted.len()] == wanted[..], "the thread's");
        assert!(read[wanted.len()..] == wanted[..], "the caller's");
        eprintln!("{n} copies, the same bytes both ways");
    }

    /// What a send costs the submitting thread, with the copy thread and
    /// without: `n` copies of the fed heap's size scattered over 160 MB.
    #[test]
    #[ignore = "manual benchmark: requires a D3D12 device"]
    fn what_a_send_costs_the_submitting_thread() {
        let host = super::super::host().expect("a D3D12 device");
        assert!(thread().is_some(), "run with LARP_COPY_FAST unset");
        const DEST: u64 = 160 << 20;
        const ARENA: u64 = 8 << 20;
        const ROUNDS: usize = 400;
        let dest = buffer(host, D3D12_HEAP_TYPE_DEFAULT, DEST);
        let (up, _) = host.upload_buffer(crate::hostmem::Pool::Streamed, ARENA).unwrap();
        let mut seed = 7u64;
        for n in [30usize, 260, 900] {
            let sets: Vec<Vec<CopyUp>> = (0..64)
                .map(|_| {
                    let mut offset = 0;
                    (0..n)
                        .map(|_| {
                            let len = (256 + random(&mut seed, 5500)) & !15;
                            if offset + len > ARENA {
                                offset = 0;
                            }
                            offset += len;
                            let at = random(&mut seed, (DEST - 8192) / 256) * 256;
                            CopyUp { class: CopyClass::Heap, to: dest.clone(), from: up.clone(), offset: offset - len, at, len }
                        })
                        .collect()
                })
                .collect();
            // [submitting thread, until the copies are done] in us, per way.
            let mut took = [[0f64; 2]; 2];
            for round in 0..2 * ROUNDS {
                let copies = refs(&sets[round % 64]);
                let fast = round % 2 == 1;
                let start = Instant::now();
                if fast {
                    host.copy_send_refs(0, &copies);
                } else {
                    host.copy_record(0, &copies);
                    super::super::COPIES_UNSIGNALLED.store(true, Ordering::Relaxed);
                }
                let sent = start.elapsed();
                drain(host);
                took[usize::from(fast)][0] += sent.as_secs_f64() * 1e6;
                took[usize::from(fast)][1] += start.elapsed().as_secs_f64() * 1e6;
            }
            let us = |v: f64| v / ROUNDS as f64;
            eprintln!(
                "n={n} us/send on the submitting thread: before {:.1}, copy thread {:.1}; until done: before {:.1}, copy thread {:.1}",
                us(took[0][0]),
                us(took[1][0]),
                us(took[0][1]),
                us(took[1][1]),
            );
        }
    }
}
