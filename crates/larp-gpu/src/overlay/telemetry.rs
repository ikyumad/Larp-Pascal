//! The PC's and this process's figures for the performance panel: CPU, RAM, VRAM and GPU of
//! the whole PC and of the game, and the names of the processor and the card. Sampled only
//! when the panel is refreshed (four times a second, [`super::perf`]'s sampler); nothing here
//! runs on a frame's path, and no lock of the submission path is taken.

use std::sync::OnceLock;
use std::time::Instant;

#[cfg(windows)]
use gpu::GpuCounters;

/// One refresh's figures.
#[derive(Clone, Debug, Default)]
pub(crate) struct Sample {
    /// The PC's processor busy share, 0 to 100 (`None` until the second sample).
    pub cpu_pc: Option<f32>,
    /// This process's processor time as a share of all the PC's, 0 to 100.
    pub cpu_game: Option<f32>,
    /// The PC's physical memory in use and total, bytes.
    pub ram_used: u64,
    pub ram_total: u64,
    /// This process's resident memory (working set) and committed private memory, bytes.
    pub ram_game: u64,
    pub commit_game: u64,
    /// This process's card memory in use and the system's budget for it, bytes.
    pub vram_game: u64,
    pub vram_budget: u64,
    /// The card's own memory (dedicated), bytes.
    pub vram_total: u64,
    /// The card's dedicated memory in use by every process (the system's GPU counter), bytes.
    pub vram_pc: Option<u64>,
    /// The busiest GPU engine's busy share, all processes and this process, 0 to 100.
    pub gpu_pc: Option<f32>,
    pub gpu_game: Option<f32>,
    /// The system's memory groups for this process: the card's own and the PC's shared with
    /// it, each `[budget, in use, available for reservation, reserved]`.
    pub vram_groups: Option<[[u64; 4]; 2]>,
    /// The names of the processor and the card.
    pub cpu_name: &'static str,
    pub gpu_name: &'static str,
}

/// The sampler kept while the panel shows: the previous counters for the deltas and the GPU
/// counters' query.
pub(crate) struct Sampler {
    prev_at: Option<Instant>,
    prev_sys: Option<(u64, u64, u64)>,
    prev_proc: Option<(u64, u64)>,
    cores: f64,
    gpu: GpuCounters,
}

impl Sampler {
    pub(crate) fn new() -> Self {
        Self {
            prev_at: None,
            prev_sys: None,
            prev_proc: None,
            cores: std::thread::available_parallelism().map_or(1, |n| n.get()) as f64,
            gpu: GpuCounters::new(),
        }
    }

    /// Samples the PC and this process. Called only at the panel's refresh.
    pub(crate) fn sample(&mut self, now: Instant) -> Sample {
        let (cpu_name, gpu_name, vram_total) = models();
        let mut s = Sample { cpu_name, gpu_name, vram_total: *vram_total, ..Default::default() };

        let sys = system_times();
        let proc = process_times();
        if let (Some(prev), Some(cur), Some(prev_at)) = (self.prev_sys, sys, self.prev_at) {
            let dt = now.duration_since(prev_at).as_secs_f64();
            s.cpu_pc = cpu_percent(prev, cur);
            if let (Some(p0), Some(p1)) = (self.prev_proc, proc) {
                s.cpu_game = process_percent(p0, p1, dt, self.cores);
            }
        }
        self.prev_sys = sys;
        self.prev_proc = proc;
        self.prev_at = Some(now);

        if let Some((total, avail)) = system_memory() {
            s.ram_total = total;
            s.ram_used = total.saturating_sub(avail);
        }
        if let Some((working, commit)) = process_memory() {
            s.ram_game = working;
            s.commit_game = commit;
        }

        if let Some(host) = crate::host::host_if_initialized() {
            s.vram_groups = host.video_memory_groups();
            if let Some([own, _]) = s.vram_groups {
                s.vram_game = own[1];
                s.vram_budget = own[0];
            }
            if let Some((_, _, luid)) = host.adapter_info() {
                self.gpu.set_luid(luid);
            }
        }
        if let Some((pc, game, vram_pc)) = self.gpu.sample() {
            s.gpu_pc = pc;
            s.gpu_game = game;
            s.vram_pc = vram_pc;
        }
        s
    }
}

/// The PC's processor busy share in percent from two samples of `GetSystemTimes`
/// (`idle`, `kernel`, `user`; the kernel's time includes the idle time).
pub(crate) fn cpu_percent(prev: (u64, u64, u64), cur: (u64, u64, u64)) -> Option<f32> {
    let idle = cur.0.saturating_sub(prev.0);
    let kernel = cur.1.saturating_sub(prev.1);
    let user = cur.2.saturating_sub(prev.2);
    let total = kernel + user;
    (total > 0).then(|| (100.0 * total.saturating_sub(idle) as f64 / total as f64) as f32)
}

/// This process's processor time as a share of all the PC's, in percent, from two
/// samples of `GetProcessTimes` (`kernel`, `user`; 100 ns units), the seconds between
/// them and the logical processors.
pub(crate) fn process_percent(prev: (u64, u64), cur: (u64, u64), elapsed_secs: f64, cores: f64) -> Option<f32> {
    let used = cur.0.saturating_sub(prev.0) + cur.1.saturating_sub(prev.1);
    let elapsed = elapsed_secs * 1e7;
    (elapsed > 0.0 && cores > 0.0).then(|| (100.0 * used as f64 / (elapsed * cores)).clamp(0.0, 100.0) as f32)
}

/// The processor's and the card's names and the card's own memory, read once.
fn models() -> &'static (String, String, u64) {
    static MODELS: OnceLock<(String, String, u64)> = OnceLock::new();
    MODELS.get_or_init(|| {
        let cpu = crate::hwinfo::cpu_name().unwrap_or_else(|| "CPU".to_owned());
        let (gpu, vram) = match crate::host::host_if_initialized().and_then(|h| h.adapter_info()) {
            Some((name, vram, _)) if !name.is_empty() => (name, vram),
            _ => {
                let hw = crate::hwinfo::detect();
                (hw.gpu.trim().to_owned(), hw.vram_mb << 20)
            }
        };
        (cpu, if gpu.is_empty() { "GPU".to_owned() } else { gpu }, vram)
    })
}

#[cfg(windows)]
fn filetime(t: windows_sys::Win32::Foundation::FILETIME) -> u64 {
    (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
}

#[cfg(windows)]
fn system_times() -> Option<(u64, u64, u64)> {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::GetSystemTimes;
    let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut idle, mut kernel, mut user) = (zero, zero, zero);
    // SAFETY: the three out pointers are valid for the call.
    let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } != 0;
    ok.then(|| (filetime(idle), filetime(kernel), filetime(user)))
}

#[cfg(windows)]
fn process_times() -> Option<(u64, u64)> {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
    // SAFETY: our own process and four valid out pointers.
    let ok = unsafe { GetProcessTimes(GetCurrentProcess(), &mut created, &mut exited, &mut kernel, &mut user) } != 0;
    ok.then(|| (filetime(kernel), filetime(user)))
}

#[cfg(windows)]
fn system_memory() -> Option<(u64, u64)> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: a zeroed structure with its length set, as the call asks.
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: `m` lives through the call.
    let ok = unsafe { GlobalMemoryStatusEx(&mut m) } != 0;
    ok.then_some((m.ullTotalPhys, m.ullAvailPhys))
}

#[cfg(windows)]
fn process_memory() -> Option<(u64, u64)> {
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS { cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32, ..Default::default() };
    // SAFETY: our own process and a sized structure.
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) } != 0;
    ok.then_some((c.WorkingSetSize as u64, c.PagefileUsage as u64))
}

#[cfg(not(windows))]
fn system_times() -> Option<(u64, u64, u64)> {
    None
}

#[cfg(not(windows))]
fn process_times() -> Option<(u64, u64)> {
    None
}

#[cfg(not(windows))]
fn system_memory() -> Option<(u64, u64)> {
    None
}

#[cfg(not(windows))]
fn process_memory() -> Option<(u64, u64)> {
    None
}

#[cfg(windows)]
mod gpu {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, TryLockError};

    use windows_sys::Win32::System::Performance::{
        PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA,
        PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
    };

    /// An open query and its two counters.
    struct Opened {
        query: PDH_HQUERY,
        engine: PDH_HCOUNTER,
        memory: PDH_HCOUNTER,
        buffer: Vec<u64>,
    }

    // SAFETY: the handles are only used under the state's mutex.
    unsafe impl Send for Opened {}

    impl Drop for Opened {
        fn drop(&mut self) {
            if !self.query.is_null() {
                // SAFETY: the query is open and ours.
                unsafe { PdhCloseQuery(self.query) };
            }
        }
    }

    /// The system's GPU counters (PDH): the busiest engine's busy share for all processes and
    /// for this one, and the card's dedicated memory in use by every process. The query is
    /// opened and primed on a thread of its own when the panel starts: the first collect loads
    /// the GPU counters' provider, which can take hundreds of milliseconds, and the present
    /// thread must not wait for it.
    pub(super) struct GpuCounters {
        state: Arc<Mutex<Option<Opened>>>,
        failed: Arc<AtomicBool>,
        luid: Option<[u32; 2]>,
        pid: u32,
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn open() -> Option<Opened> {
        let mut query: PDH_HQUERY = std::ptr::null_mut();
        // SAFETY: a new query handle; the counter paths are static wide strings.
        if unsafe { PdhOpenQueryW(std::ptr::null(), 0, &mut query) } != 0 {
            return None;
        }
        let engine_path = wide("\\GPU Engine(*)\\Utilization Percentage");
        let memory_path = wide("\\GPU Adapter Memory(*)\\Dedicated Usage");
        let (mut engine, mut memory) = (std::ptr::null_mut(), std::ptr::null_mut());
        // SAFETY: an open query and live wide paths.
        let ok = unsafe {
            PdhAddEnglishCounterW(query, engine_path.as_ptr(), 0, &mut engine) == 0
                && PdhAddEnglishCounterW(query, memory_path.as_ptr(), 0, &mut memory) == 0
        };
        if !ok {
            // SAFETY: the query is open and ours.
            unsafe { PdhCloseQuery(query) };
            return None;
        }
        Some(Opened { query, engine, memory, buffer: Vec::new() })
    }

    impl GpuCounters {
        pub(super) fn new() -> Self {
            let state: Arc<Mutex<Option<Opened>>> = Arc::new(Mutex::new(None));
            let failed = Arc::new(AtomicBool::new(false));
            let (s, f) = (Arc::clone(&state), Arc::clone(&failed));
            let _ = std::thread::Builder::new().name("larp-perf-gpu".into()).spawn(move || match open() {
                Some(opened) => {
                    // The first collect primes the rate counters.
                    // SAFETY: an open query of ours.
                    unsafe { PdhCollectQueryData(opened.query) };
                    *s.lock().unwrap_or_else(|e| e.into_inner()) = Some(opened);
                }
                None => f.store(true, Ordering::Release),
            });
            Self { state, failed, luid: None, pid: std::process::id() }
        }

        pub(super) fn set_luid(&mut self, luid: [u32; 2]) {
            self.luid = Some(luid);
        }

        pub(super) fn sample(&mut self) -> Option<(Option<f32>, Option<f32>, Option<u64>)> {
            if self.failed.load(Ordering::Acquire) {
                return None;
            }
            let mut guard = match self.state.try_lock() {
                Ok(guard) => guard,
                Err(TryLockError::WouldBlock) => return None,
                Err(TryLockError::Poisoned(e)) => e.into_inner(),
            };
            let opened = guard.as_mut()?;
            // SAFETY: an open query of ours.
            if unsafe { PdhCollectQueryData(opened.query) } != 0 {
                return None;
            }
            let (pc, game) = self.engines(opened);
            let vram = self.dedicated(opened);
            Some((pc, game, vram))
        }

        /// The busiest engine's busy share for all processes and for this one.
        fn engines(&self, opened: &mut Opened) -> (Option<f32>, Option<f32>) {
            let Some(items) = array(opened, opened.engine) else {
                return (None, None);
            };
            let pid_prefix = format!("pid_{}_", self.pid);
            let mut all = (None::<f32>, false);
            let mut ours = (None::<f32>, false);
            for (name, value) in &items {
                if !self.matches_luid(name) {
                    continue;
                }
                let value = *value as f32;
                all.0 = Some(all.0.map_or(value, |v: f32| v.max(value)));
                all.1 = true;
                if name.starts_with(&pid_prefix) {
                    ours.0 = Some(ours.0.map_or(value, |v: f32| v.max(value)));
                    ours.1 = true;
                }
            }
            if !all.1 {
                // No instance named the adapter's LUID: take every engine.
                for (name, value) in &items {
                    let value = *value as f32;
                    all.0 = Some(all.0.map_or(value, |v: f32| v.max(value)));
                    if name.starts_with(&pid_prefix) {
                        ours.0 = Some(ours.0.map_or(value, |v: f32| v.max(value)));
                    }
                }
            }
            (all.0, ours.0)
        }

        /// The card's dedicated memory in use by every process, bytes.
        fn dedicated(&self, opened: &mut Opened) -> Option<u64> {
            let items = array(opened, opened.memory)?;
            let mut sum = 0u64;
            let mut matched = false;
            for (name, value) in &items {
                if self.matches_luid(name) {
                    sum = sum.saturating_add(*value as u64);
                    matched = true;
                }
            }
            if !matched {
                sum = items.iter().map(|(_, v)| *v as u64).fold(0u64, u64::saturating_add);
            }
            (matched || !items.is_empty()).then_some(sum)
        }

        fn matches_luid(&self, name: &str) -> bool {
            match self.luid {
                Some([high, low]) => name.contains(&format!("luid_0x{high:08x}_0x{low:08x}")),
                None => true,
            }
        }
    }

    fn array(opened: &mut Opened, counter: PDH_HCOUNTER) -> Option<Vec<(String, f64)>> {
        let mut size = 0u32;
        let mut count = 0u32;
        // SAFETY: a null buffer asks for the size and count.
        let first = unsafe {
            PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, std::ptr::null_mut())
        };
        if first != PDH_MORE_DATA && first != 0 {
            return None;
        }
        if size == 0 || count == 0 {
            return Some(Vec::new());
        }
        opened.buffer.resize(size.div_ceil(8) as usize, 0);
        // SAFETY: the buffer is `size` bytes, as the call asked.
        let second = unsafe {
            PdhGetFormattedCounterArrayW(
                counter,
                PDH_FMT_DOUBLE,
                &mut size,
                &mut count,
                opened.buffer.as_mut_ptr().cast(),
            )
        };
        if second != 0 {
            return None;
        }
        // SAFETY: the call filled `count` items in the buffer.
        let items = unsafe {
            std::slice::from_raw_parts(opened.buffer.as_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>(), count as usize)
        };
        let mut out = Vec::with_capacity(items.len());
        for item in items {
            let status = item.FmtValue.CStatus;
            if status != 0 && status != 1 {
                continue;
            }
            // SAFETY: the union holds a double for PDH_FMT_DOUBLE.
            let value = unsafe { item.FmtValue.Anonymous.doubleValue };
            if !value.is_finite() {
                continue;
            }
            // SAFETY: the name is a null-terminated wide string owned by the buffer.
            let name = unsafe { wstr(item.szName) };
            out.push((name, value));
        }
        Some(out)
    }

    /// A null-terminated wide string as a `String`.
    unsafe fn wstr(ptr: *const u16) -> String {
        if ptr.is_null() {
            return String::new();
        }
        let mut len = 0usize;
        // SAFETY: the caller guarantees a null-terminated string.
        while unsafe { *ptr.add(len) } != 0 {
            len += 1;
        }
        // SAFETY: `len` units before the terminator.
        String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(ptr, len) })
    }
}

#[cfg(not(windows))]
struct GpuCounters;

#[cfg(not(windows))]
impl GpuCounters {
    fn new() -> Self {
        Self
    }

    fn set_luid(&mut self, _luid: [u32; 2]) {}

    fn sample(&mut self) -> Option<(Option<f32>, Option<f32>, Option<u64>)> {
        None
    }
}

/// Times each system call the sampler makes and the whole sample, for the
/// offline bench (`overlay::perf::tests::overlay_bench_refresh`): name,
/// median, mean and max in microseconds.
#[cfg(test)]
pub(crate) fn bench_calls(iterations: usize) -> Vec<(&'static str, f64, f64, f64)> {
    fn time(mut f: impl FnMut(), n: usize) -> (f64, f64, f64) {
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            let t = Instant::now();
            f();
            v.push(t.elapsed().as_secs_f64() * 1e6);
        }
        v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        (v[v.len() / 2], v.iter().sum::<f64>() / v.len() as f64, *v.last().unwrap_or(&0.0))
    }
    let mut out = Vec::new();
    let (m, a, x) = time(|| {
        std::hint::black_box(system_times());
    }, iterations);
    out.push(("GetSystemTimes", m, a, x));
    let (m, a, x) = time(|| {
        std::hint::black_box(process_times());
    }, iterations);
    out.push(("GetProcessTimes", m, a, x));
    let (m, a, x) = time(|| {
        std::hint::black_box(system_memory());
    }, iterations);
    out.push(("GlobalMemoryStatusEx", m, a, x));
    let (m, a, x) = time(|| {
        std::hint::black_box(process_memory());
    }, iterations);
    out.push(("K32GetProcessMemoryInfo", m, a, x));
    let t = Instant::now();
    std::hint::black_box(models());
    let models_us = t.elapsed().as_secs_f64() * 1e6;
    out.push(("models() first call (once)", models_us, models_us, models_us));
    let t = Instant::now();
    let mut gpu = GpuCounters::new();
    let mut primed = false;
    while t.elapsed().as_secs_f64() < 5.0 {
        if gpu.sample().is_some() {
            primed = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let prime_us = t.elapsed().as_secs_f64() * 1e6;
    out.push(("PDH first sample (open + first collect, once)", prime_us, prime_us, prime_us));
    if primed {
        let (m, a, x) = time(|| {
            std::hint::black_box(gpu.sample());
        }, iterations);
        out.push(("PDH GPU counters (collect + 2 arrays)", m, a, x));
    }
    let mut sampler = Sampler::new();
    let _ = sampler.sample(Instant::now());
    let (m, a, x) = time(|| {
        std::hint::black_box(sampler.sample(Instant::now()));
    }, iterations);
    out.push(("Sampler::sample (all of the above)", m, a, x));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_percent_is_the_busy_share_of_the_pc() {
        // kernel includes idle: total = kernel + user = 150, busy = 150 - 50 = 100.
        let got = cpu_percent((0, 0, 0), (50, 100, 50)).unwrap();
        assert!((got - 66.6667).abs() < 0.01, "{got}");
        assert_eq!(cpu_percent((10, 20, 30), (10, 20, 30)), None);
        assert_eq!(cpu_percent((0, 0, 0), (0, 0, 0)), None);
        // An idle PC: all of the kernel's time is idle.
        assert_eq!(cpu_percent((0, 0, 0), (100, 100, 0)), Some(0.0));
        // A fully busy PC: no idle time.
        assert_eq!(cpu_percent((0, 0, 0), (0, 100, 100)), Some(100.0));
    }

    #[test]
    fn process_percent_is_a_share_of_all_the_pc() {
        // 2 s of processor time in 1 s on 4 logical processors: 50 % of the PC.
        let got = process_percent((0, 0), (10_000_000, 10_000_000), 1.0, 4.0).unwrap();
        assert!((got - 50.0).abs() < 0.01, "{got}");
        // One core busy on 4: 25 %.
        let got = process_percent((0, 0), (0, 10_000_000), 1.0, 4.0).unwrap();
        assert!((got - 25.0).abs() < 0.01, "{got}");
        // Never above the whole PC.
        assert_eq!(process_percent((0, 0), (100_000_000, 100_000_000), 1.0, 4.0), Some(100.0));
        assert_eq!(process_percent((0, 0), (10, 10), 0.0, 4.0), None);
        assert_eq!(process_percent((0, 0), (10, 10), 1.0, 0.0), None);
    }
}
