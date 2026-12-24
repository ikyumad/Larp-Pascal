//! `LARP_MESH_RASTER_PROBE=1` (diagnostic, off by default; needs `LARP_CARD_TIMES=1`):
//! what the rasterisation of emulated mesh draws costs on the card, and why.
//!
//! The run goes round the modes below, [`WINDOWS`] frame-line reports each, so one
//! stay in one place compares them. The stretches of [`crate::cardzones`] are named
//! by mode and by the targets drawn to. Only draws with colour targets are cut short:
//! the title's depth passes stay whole, so its occlusion culling sees the same scene.
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D12::*;

/// As the title draws.
pub(crate) const NORMAL: usize = 0;
/// Colour draws cut to one pixel: vertex work and state changes, no pixel work.
pub(crate) const PIXEL: usize = 1;
/// Colour draws not sent: state changes alone.
pub(crate) const SKIP: usize = 2;
/// As the title draws, with the card's pipeline statistics.
const COUNT: usize = 3;
/// As the title draws, with a mark at each change of pipeline.
const SHADERS: usize = 4;
const NAMES: [&str; 5] = ["normal", "1 pixel", "sem desenho", "contagem", "por shader"];
/// Reports a mode stays for.
const WINDOWS: usize = 2;
/// Batches whose statistics are under way at once.
const SLOTS: usize = 16384;
const STATS: usize = size_of::<D3D12_QUERY_DATA_PIPELINE_STATISTICS>();

/// What a draw brings along for the probe.
pub(crate) struct Draw {
    /// The targets it draws to.
    class: &'static str,
    /// Has colour targets.
    pub(crate) colour: bool,
    pipeline: &'static str,
    /// The title's scissors at this draw.
    scissors: Vec<RECT>,
}

pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LARP_MESH_RASTER_PROBE").is_some_and(|v| v == "1") && crate::cardzones::times())
}

fn intern(text: String) -> &'static str {
    static TEXTS: Mutex<Option<HashMap<String, &'static str>>> = Mutex::new(None);
    let mut texts = TEXTS.lock().unwrap_or_else(|e| e.into_inner());
    let texts = texts.get_or_insert_default();
    if let Some(&t) = texts.get(&text) {
        return t;
    }
    let kept: &'static str = Box::leak(text.clone().into_boxed_str());
    texts.insert(text, kept);
    kept
}

impl Draw {
    pub(crate) fn new(targets: &str, colour: bool, pipeline: &str, scissors: &[RECT]) -> Self {
        Self { class: intern(targets.to_owned()), colour, pipeline: intern(pipeline.to_owned()), scissors: scissors.to_vec() }
    }
}

static WINDOW: AtomicUsize = AtomicUsize::new(0);

fn mode_of(window: usize) -> usize {
    window / WINDOWS % NAMES.len()
}

pub(crate) fn mode() -> usize {
    mode_of(WINDOW.load(Ordering::Relaxed))
}

/// The one pixel [`PIXEL`] leaves of the title's scissors.
fn one_pixel(scissors: &[RECT]) -> Option<RECT> {
    let r = scissors.first()?;
    Some(RECT { left: r.left, top: r.top, right: r.left + 1, bottom: r.top + 1 })
}

/// One batch's rasterisation, from its first state change to its last draw.
pub(crate) struct Batch {
    mode: usize,
    slot: Option<usize>,
}

impl Batch {
    /// Marks the start on the card. `first` is the batch's first draw.
    pub(crate) fn begin(list: &crate::host::HostList, first: Option<&Draw>) -> Option<Self> {
        let first = first.filter(|_| on())?;
        let mode = mode();
        crate::cardzones::own(list, intern(format!("malha {} | {}", NAMES[mode], first.class)));
        let slot = (mode == COUNT).then(|| counters()?.begin(&list.list, first.class)).flatten();
        Some(Self { mode, slot })
    }

    /// Behind the draw's own state changes, ahead of its draw; false leaves the draw out.
    pub(crate) fn draw(&self, list: &crate::host::HostList, draw: Option<&Draw>) -> bool {
        let Some(draw) = draw else { return true };
        if self.mode == SHADERS {
            crate::cardzones::own(list, intern(format!("malha por shader | {} | {}", draw.class, draw.pipeline)));
        }
        if self.mode == PIXEL && draw.colour && let Some(r) = one_pixel(&draw.scissors) {
            crate::draw::scissors(list, &[r]);
        } else if self.mode == PIXEL && !draw.scissors.is_empty() {
            crate::draw::scissors(list, &draw.scissors);
        }
        self.mode != SKIP || !draw.colour
    }

    /// Behind the batch's last draw: puts the title's scissors back.
    pub(crate) fn end(self, list: &crate::host::HostList, last: Option<&Draw>) {
        if self.mode == PIXEL && let Some(last) = last && !last.scissors.is_empty() {
            crate::draw::scissors(list, &last.scissors);
        }
        if let (Some(slot), Some(c)) = (self.slot, counters()) {
            c.end(&list.list, slot);
        }
    }
}

struct Counters {
    heap: ID3D12QueryHeap,
    back: ID3D12Resource,
    mapped: usize,
    next: AtomicU32,
    /// Whose statistics each slot holds.
    classes: Mutex<Vec<Option<&'static str>>>,
    sums: Mutex<BTreeMap<&'static str, [u64; 6]>>,
    frames: Mutex<f64>,
}

fn counters() -> Option<&'static Counters> {
    static COUNTERS: OnceLock<Option<Counters>> = OnceLock::new();
    COUNTERS.get_or_init(|| make(&crate::host::host_if_initialized()?.device)).as_ref()
}

fn make(device: &ID3D12Device) -> Option<Counters> {
    let props = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() };
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: (SLOTS * STATS) as u64,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    let queries = D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_PIPELINE_STATISTICS, Count: SLOTS as u32, NodeMask: 0 };
    let (mut heap, mut back) = (None::<ID3D12QueryHeap>, None::<ID3D12Resource>);
    let mut mapped = std::ptr::null_mut();
    // SAFETY: valid descriptions; the buffer stays mapped for as long as it lives (the process).
    unsafe {
        device.CreateQueryHeap(&queries, &mut heap).ok()?;
        device.CreateCommittedResource(&props, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COPY_DEST, None, &mut back).ok()?;
        back.as_ref()?.Map(0, None, Some(&mut mapped)).ok()?;
        std::ptr::write_bytes(mapped.cast::<u8>(), 0, SLOTS * STATS);
    }
    Some(Counters {
        heap: heap?,
        back: back?,
        mapped: mapped as usize,
        next: AtomicU32::new(0),
        classes: Mutex::new(vec![None; SLOTS]),
        sums: Mutex::default(),
        frames: Mutex::new(0.0),
    })
}

impl Counters {
    fn begin(&self, l: &ID3D12GraphicsCommandList, class: &'static str) -> Option<usize> {
        let slot = self.next.fetch_add(1, Ordering::Relaxed) as usize % SLOTS;
        let mut classes = self.classes.lock().unwrap_or_else(|e| e.into_inner());
        self.take(slot, &mut classes);
        classes[slot] = Some(class);
        // SAFETY: an open list and its own heap; the slot was last used thousands of batches ago.
        unsafe { l.BeginQuery(&self.heap, D3D12_QUERY_TYPE_PIPELINE_STATISTICS, slot as u32) };
        Some(slot)
    }

    fn end(&self, l: &ID3D12GraphicsCommandList, slot: usize) {
        // SAFETY: as in `begin`; the read-back buffer holds every slot.
        unsafe {
            l.EndQuery(&self.heap, D3D12_QUERY_TYPE_PIPELINE_STATISTICS, slot as u32);
            l.ResolveQueryData(&self.heap, D3D12_QUERY_TYPE_PIPELINE_STATISTICS, slot as u32, 1, &self.back, (slot * STATS) as u64);
        }
    }

    /// Adds what the slot holds to its class and empties it.
    fn take(&self, slot: usize, classes: &mut [Option<&'static str>]) {
        let Some(class) = classes[slot].take() else { return };
        // SAFETY: mapped for the process; the card is done with the slot (see `begin`, `window`).
        let s = unsafe {
            let at = (self.mapped as *mut D3D12_QUERY_DATA_PIPELINE_STATISTICS).add(slot);
            let s = std::ptr::read_volatile(at);
            std::ptr::write_volatile(at, Default::default());
            s
        };
        let mut sums = self.sums.lock().unwrap_or_else(|e| e.into_inner());
        let sum = sums.entry(class).or_default();
        for (a, b) in sum.iter_mut().zip([1, s.IAPrimitives, s.VSInvocations, s.CInvocations, s.CPrimitives, s.PSInvocations]) {
            *a += b;
        }
    }
}

/// At the frame line's report, over `frames` frames: the next window begins.
pub(crate) fn window(frames: f64) {
    if !on() {
        return;
    }
    let ended = WINDOW.fetch_add(1, Ordering::Relaxed);
    tracing::info!("mesh_probe: janela {ended} acabou, modo {}, {frames:.0} quadros; agora {}", NAMES[mode_of(ended)], NAMES[mode_of(ended + 1)]);
    let Some(c) = (ended >= COUNT * WINDOWS).then(counters).flatten() else { return };
    let mut counted = c.frames.lock().unwrap_or_else(|e| e.into_inner());
    if mode_of(ended) == COUNT {
        *counted += frames;
    } else if *counted > 0.0 {
        // A whole window since the last batch that counted: the card is done with them all.
        let mut classes = c.classes.lock().unwrap_or_else(|e| e.into_inner());
        (0..SLOTS).for_each(|slot| c.take(slot, &mut classes));
        let n = std::mem::take(&mut *counted);
        for (class, s) in std::mem::take(&mut *c.sums.lock().unwrap_or_else(|e| e.into_inner())) {
            let [batches, prims, vs, clip_in, clip_out, ps] = s.map(|v| v as f64 / n);
            tracing::info!(
                "mesh_probe contagem | {class} | por quadro: lotes={batches:.1} triangulos={prims:.0} vertices={vs:.0} \
                 triangulos_no_recorte={clip_in:.0} triangulos_na_tela={clip_out:.0} pixels={ps:.0}"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_go_round_two_windows_each() {
        let modes: Vec<usize> = (0..12).map(mode_of).collect();
        assert_eq!(modes, [0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 0, 0]);
    }

    #[test]
    fn one_pixel_stays_at_the_scissors_corner() {
        let r = one_pixel(&[RECT { left: 8, top: 16, right: 1280, bottom: 720 }]).unwrap();
        assert_eq!((r.left, r.top, r.right, r.bottom), (8, 16, 9, 17));
        assert!(one_pixel(&[]).is_none());
    }

    #[test]
    fn texts_are_kept_once() {
        assert!(std::ptr::eq(intern("a b".to_owned()), intern("a b".to_owned())));
    }

    /// Two draws of one triangle, whole and cut to a pixel, come out as counted, and a slot is empty once taken.
    #[test]
    #[ignore = "needs a D3D12 card"]
    fn the_card_counts_what_was_drawn() {
        use windows::Win32::Graphics::Direct3D::{D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST, Fxc::D3DCompile};
        use windows::core::{Interface, s};
        const VS: &str = "float4 main(uint i : SV_VertexID) : SV_Position { return float4(i == 1 ? 1 : 0, i == 2 ? 1 : 0, 0.5, 1); }";
        // SAFETY: the test's own device and objects, waited for before they go.
        unsafe {
            let mut device: Option<ID3D12Device> = None;
            D3D12CreateDevice(None, windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0, &mut device).unwrap();
            let device = device.unwrap();
            let c = make(&device).expect("the counters");
            let (mut blob, mut code) = (None, None);
            D3D12SerializeRootSignature(&D3D12_ROOT_SIGNATURE_DESC::default(), D3D_ROOT_SIGNATURE_VERSION_1_0, &mut blob, None).unwrap();
            let blob = blob.unwrap();
            let root: ID3D12RootSignature =
                device.CreateRootSignature(0, std::slice::from_raw_parts(blob.GetBufferPointer().cast(), blob.GetBufferSize())).unwrap();
            D3DCompile(VS.as_ptr().cast(), VS.len(), None, None, None, s!("main"), s!("vs_5_1"), 0, 0, &mut code, None).unwrap();
            let code = code.unwrap();
            const PS: &str = "float4 main() : SV_Target { return 1; }";
            let mut pixel = None;
            D3DCompile(PS.as_ptr().cast(), PS.len(), None, None, None, s!("main"), s!("ps_5_1"), 0, 0, &mut pixel, None).unwrap();
            let pixel = pixel.unwrap();
            let format = windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R8G8B8A8_UNORM;
            let mut target: Option<ID3D12Resource> = None;
            device
                .CreateCommittedResource(
                    &D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
                    D3D12_HEAP_FLAG_NONE,
                    &D3D12_RESOURCE_DESC {
                        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                        Width: 64,
                        Height: 64,
                        DepthOrArraySize: 1,
                        MipLevels: 1,
                        Format: format,
                        SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                        Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
                        ..Default::default()
                    },
                    D3D12_RESOURCE_STATE_RENDER_TARGET,
                    None,
                    &mut target,
                )
                .unwrap();
            let views: ID3D12DescriptorHeap = device
                .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV, NumDescriptors: 1, ..Default::default() })
                .unwrap();
            let view = views.GetCPUDescriptorHandleForHeapStart();
            device.CreateRenderTargetView(target.as_ref().unwrap(), None, view);
            let mut formats = [windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_UNKNOWN; 8];
            formats[0] = format;
            let mut blend = D3D12_BLEND_DESC::default();
            blend.RenderTarget[0].RenderTargetWriteMask = 15;
            let desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
                PS: D3D12_SHADER_BYTECODE { pShaderBytecode: pixel.GetBufferPointer(), BytecodeLength: pixel.GetBufferSize() },
                BlendState: blend,
                NumRenderTargets: 1,
                RTVFormats: formats,
                pRootSignature: std::mem::ManuallyDrop::new(Some(root.clone())),
                VS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.GetBufferPointer(), BytecodeLength: code.GetBufferSize() },
                SampleMask: u32::MAX,
                RasterizerState: D3D12_RASTERIZER_DESC { FillMode: D3D12_FILL_MODE_SOLID, CullMode: D3D12_CULL_MODE_NONE, ..Default::default() },
                PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
                SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                ..Default::default()
            };
            let pso: ID3D12PipelineState = device.CreateGraphicsPipelineState(&desc).unwrap();
            drop(std::mem::ManuallyDrop::into_inner(desc.pRootSignature));
            let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC::default()).unwrap();
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).unwrap();
            let l: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, &pso).unwrap();
            l.SetGraphicsRootSignature(&root);
            l.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            l.RSSetViewports(&[D3D12_VIEWPORT { Width: 64.0, Height: 64.0, MaxDepth: 1.0, ..Default::default() }]);
            l.OMSetRenderTargets(1, Some(&view), false, None);
            // The whole target, then what `one_pixel` leaves of the triangle's own corner.
            let whole = RECT { left: 32, top: 0, right: 64, bottom: 64 };
            for (class, r) in [("teste", whole), ("um pixel", one_pixel(&[RECT { top: 20, ..whole }]).unwrap())] {
                l.RSSetScissorRects(&[r]);
                let slot = c.begin(&l, class).unwrap();
                l.DrawInstanced(3, 1, 0, 0);
                c.end(&l, slot);
            }
            l.Close().unwrap();
            queue.ExecuteCommandLists(&[Some(l.cast().unwrap())]);
            let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
            queue.Signal(&fence, 1).unwrap();
            fence.SetEventOnCompletion(1, Default::default()).unwrap();
            for _ in 0..2 {
                let mut classes = c.classes.lock().unwrap();
                (0..4).for_each(|slot| c.take(slot, &mut classes));
                let sums = c.sums.lock().unwrap();
                // The triangle covers half of a 32x32 square.
                assert_eq!(sums["teste"][..5], [1, 1, 3, 1, 1], "batches, triangles, vertices, triangles in and out of the clipper");
                assert!((480..=560).contains(&sums["teste"][5]), "pixels: {}", sums["teste"][5]);
                assert_eq!(sums["um pixel"][2], 3);
                assert!(sums["um pixel"][5] <= 4, "pixels: {}", sums["um pixel"][5]);
            }
        }
    }
}
