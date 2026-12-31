//! Synchronous GPU-complete throughput; intentionally separate from displayed FPS.
use crate::{app, canvas_fixture, jobs, view};
use rune::text::pixel_compare::Image;
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

#[test]
#[ignore = "release GPU throughput benchmark; requires Metal access and an explicit copied CODECALLNAVIGATOR_DATA_DIR"]
fn canvas_gpu_frame_completion() -> anyhow::Result<()> {
    assert!(
        !std::hint::black_box(cfg!(debug_assertions)),
        "Run with --release"
    );
    assert!(
        std::env::var_os("CODECALLNAVIGATOR_DATA_DIR").is_some(),
        "Use a copied profiling workspace"
    );
    use rune::render::Gpu;
    let gpu = Gpu::try_new(Gpu::instance(), None).map_err(|error| anyhow::anyhow!(error))?;
    println!(
        "Synchronous offscreen GPU-complete throughput; NOT displayed FPS. adapter={:?}",
        gpu.adapter.get_info()
    );
    for scale in [1.0, 2.0] {
        compare_blood("boundary", scale, None)?;
    }
    for name in ["dense", "saved"] {
        for scale in [1.0, 2.0] {
            measure(&gpu, name, scale)?;
        }
    }
    Ok(())
}

fn measure(gpu: &rune::render::Gpu, name: &str, scale: f32) -> anyhow::Result<()> {
    use rune::render::{KIND_SEGMENT, OFFSCREEN_FORMAT, Offscreen, Renderer};
    use std::time::Instant;
    let mut rt = runtime(name, scale)?;
    let scene = graph_input(&rt)?;
    let origin = rt.state.nav.camera.pan;
    let zoom = rt.state.nav.camera.zoom;
    let nodes = rt.state.graph_view.nodes.len();
    let edges = rt.state.graph_view.edges.len();
    let size = ((1900.0 * scale) as u32, (1100.0 * scale) as u32);
    let format = if rt.srgb_blend() {
        OFFSCREEN_FORMAT.remove_srgb_suffix()
    } else {
        OFFSCREEN_FORMAT
    };
    let target = Offscreen::with_format(&gpu.device, size.0, size.1, format);
    let mut renderer = Renderer::new(&gpu.device, format);
    renderer.set_srgb_blend(rt.srgb_blend());
    let mut update = Vec::new();
    let mut encode = Vec::new();
    let mut complete = Vec::new();
    let mut segments = Vec::new();
    let mut instances = Vec::new();
    let mut renderer_diagnostic = serde_json::Value::Null;
    let mut reference = None;
    for frame in 0..40 {
        let began = Instant::now();
        rt.state.nav.camera.pan = [
            origin[0] + (frame as f32 * 0.2).sin() * 180.0,
            origin[1] + (frame as f32 * 0.2).cos() * 90.0,
        ];
        rt.invalidate();
        rt.frame(1.0 / 60.0);
        let update_ms = began.elapsed().as_secs_f64() * 1000.0;
        renderer.upload_images(&gpu.device, &gpu.queue, &mut rt.images);
        renderer.prepare_surfaces(&gpu.device, &gpu.queue, &rt.surfaces, size);
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        renderer.prepare(
            &gpu.device,
            &gpu.queue,
            &mut rt.text.atlas,
            &rt.instances,
            size,
        );
        if frame == 10 {
            renderer_diagnostic = renderer_diagnostics(&rt, &renderer, name, nodes);
        }
        renderer.draw(&mut encoder, &target.view, rt.clear_color());
        renderer.submit(&gpu.queue, encoder);
        let encoded_ms = began.elapsed().as_secs_f64() * 1000.0;
        gpu.device.poll(wgpu::PollType::wait_indefinitely())?;
        let complete_ms = began.elapsed().as_secs_f64() * 1000.0;
        // Preserve the actual frame, including shell overlays. As in the
        // Blood replay, the capture readback is outside the timing interval.
        if frame == 10 {
            let mut copy = gpu.device.create_command_encoder(&Default::default());
            target.copy(&mut copy);
            gpu.queue.submit([copy.finish()]);
            reference = Some(target.read(&gpu.device));
        }
        if frame >= 10 {
            update.push(update_ms);
            encode.push(encoded_ms - update_ms);
            complete.push(complete_ms);
            segments.push(
                rt.instances
                    .iter()
                    .filter(|i| i.params[1] == KIND_SEGMENT)
                    .count(),
            );
            instances.push(rt.instances.len());
        }
    }
    println!(
        "{}",
        serde_json::json!({"workload":name,"scale":scale,"scope":"rune-full-window","renderer":renderer_diagnostic,"size_px":[size.0,size.1],"nodes":nodes,"edges":edges,"zoom":zoom,"warmup":10,"frames":30,"update_ms":stats(update),"upload_encode_ms":stats(encode),"gpu_complete_frame_ms":stats(complete),"mean_segments":segments.iter().sum::<usize>()/segments.len(),"mean_instances":instances.iter().sum::<usize>()/instances.len()})
    );
    let full = Image {
        width: size.0,
        height: size.1,
        rgb: reference
            .expect("frame 10")
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect(),
    };
    let crop = scene.crop(&full, scene.origin, scale, &format!("rune-{name}-{scale}x"))?;
    compare_blood(name, scale, Some((scene, crop)))
}

struct GraphInput {
    bytes: Vec<u8>,
    origin: [f32; 2],
    viewport: [f32; 2],
    nodes: usize,
    edges: usize,
    zoom: f32,
}

impl GraphInput {
    fn crop(
        &self,
        image: &Image,
        origin: [f32; 2],
        scale: f32,
        name: &str,
    ) -> anyhow::Result<Image> {
        let [x, y] = origin.map(|v| (v * scale).round() as u32);
        let [width, height] = self.viewport.map(|v| (v * scale).floor() as u32);
        anyhow::ensure!(
            width > 0 && height > 0 && x + width <= image.width && y + height <= image.height,
            "Viewport outside {name} capture ({}x{})",
            image.width,
            image.height
        );
        let mut rgb = Vec::with_capacity((width * height * 3) as usize);
        for row in y..y + height {
            let at = ((row * image.width + x) * 3) as usize;
            rgb.extend_from_slice(&image.rgb[at..at + (width * 3) as usize]);
        }
        let crop = Image { width, height, rgb };
        if let Some(dir) = std::env::var_os("CODECALLNAVIGATOR_FIDELITY_CAPTURES") {
            std::fs::create_dir_all(&dir)?;
            crop.write_png(&Path::new(&dir).join(format!("{name}.png")))?;
        }
        anyhow::ensure!(
            crop.rgb
                .as_chunks::<3>()
                .0
                .iter()
                .any(|p| p != &crop.rgb[..3]),
            "Blank {name} canvas"
        );
        Ok(crop)
    }
}

// These are observations, not a pass threshold. Rune also composites the
// floating toolbar over the bottom of the graph and uses a different atlas.
fn compare_pixels(reference: &Image, blood: &Image) -> serde_json::Value {
    let mut different = 0u64;
    let mut total = 0u64;
    let mut maximum = 0u8;
    for (a, b) in reference
        .rgb
        .as_chunks::<3>()
        .0
        .iter()
        .zip(blood.rgb.as_chunks::<3>().0.iter())
    {
        if a != b {
            different += 1;
        }
        for (&left, &right) in a.iter().zip(b) {
            let delta = left.abs_diff(right);
            total += u64::from(delta);
            maximum = maximum.max(delta);
        }
    }
    serde_json::json!({"size_px":[blood.width,blood.height],"different_pixels":different,
        "max_channel_delta":maximum,"mean_absolute_channel_delta":total as f64/blood.rgb.len() as f64})
}

// Serialize once, outside both timing loops. The child receives only the
// settled projection and camera, never a workspace or the analyzer inputs.
fn graph_input(rt: &rune::Runtime<app::State>) -> anyhow::Result<GraphInput> {
    let [left, top, width, height] = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("graph-canvas"))
        .ok_or_else(|| anyhow::anyhow!("No settled graph viewport"))?
        .rect;
    anyhow::ensure!(width > 0.0 && height > 0.0, "Empty graph viewport");
    let graph = &rt.state.graph_view;
    let kit = crate::theme::kit(true);
    let [x, y] = rt.state.nav.camera.pan;
    let zoom = rt.state.nav.camera.zoom;
    let emphasis = rt.state.canvas_emphasis();
    let cards: Vec<_> = graph
        .nodes
        .iter()
        .enumerate().map(|(index,card)| {
            let [x, y] = card.position;
            let [width, height] = card.size;
            serde_json::json!({
                "x": x, "y": y, "width": width, "height": height,
                "label": card.label, "detail": view::node_detail(card),
                "selected":emphasis.is_anchor(index),"cyclic":card.cyclic,
                "entry":card.application_start || card.entry_root || card.boundary_gateway.is_some() || card.architecture_entry
            })
        })
        .collect();
    let edges: Vec<_> = graph
        .edges
        .iter()
        .map(|edge| {
            let (_, dashed) = crate::edges::appearance(edge.classification, &kit);
            let callback = edge.classification.kind
                == codecallnavigator::model::RelationshipKind::FunctionReference;
            let points: Vec<_> = edge
                .points
                .iter()
                .map(|[x, y]| serde_json::json!({"x":x,"y":y}))
                .collect();
            serde_json::json!({
                "source": edge.from, "target": edge.to, "count": edge.count,
                "callback": callback, "dashed": dashed, "points": points
            })
        })
        .collect();
    let bytes = serde_json::to_vec(&serde_json::json!({
        "cards":cards,"edges":edges,"x":x,"y":y,"zoom":zoom,"width":width,"height":height
    }))?;
    Ok(GraphInput {
        bytes,
        origin: [left, top],
        viewport: [width, height],
        nodes: cards.len(),
        edges: edges.len(),
        zoom,
    })
}

#[derive(Debug, serde::Deserialize)]
struct BloodSample {
    update_ns: u64,
    complete_ns: u64,
    strokes: u64,
    arrows: u64,
    cards: u64,
    encoded_strokes: u64,
    encoded_tris: u64,
    encoded_quads: u64,
    encoded_runs: u64,
}

#[derive(serde::Deserialize)]
struct BloodFrames {
    baseline: u64,
    warm: u64,
    peak: u64,
    cards: usize,
    edges: usize,
    zoom: f32,
    width: f32,
    height: f32,
    mesh: bool,
    metal: bool,
    frames: Vec<BloodSample>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum Backend {
    Standard,
    Mesh,
    Metal,
}

impl Backend {
    fn name(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Mesh => "mesh",
            Self::Metal => "metal",
        }
    }

    fn validate(self, frame: &BloodSample) -> anyhow::Result<()> {
        anyhow::ensure!(
            frame.complete_ns >= frame.update_ns && frame.update_ns > 0,
            "Invalid Blood {self:?} frame timing"
        );
        // The SDK culls padded geometry against the viewport. The Metal
        // pass submits one instance per input and clips on the GPU.
        let edges = match self {
            Self::Standard => {
                frame.encoded_strokes <= frame.strokes && frame.encoded_tris <= frame.arrows
            }
            Self::Mesh => {
                frame.encoded_strokes == 0 && frame.encoded_tris <= frame.arrows + 2 * frame.strokes
            }
            Self::Metal => {
                frame.encoded_strokes == frame.strokes && frame.encoded_tris == frame.arrows
            }
        };
        anyhow::ensure!(
            edges
                && frame.encoded_quads <= frame.cards + 1
                && frame.encoded_runs <= frame.cards * 2,
            "Invalid {self:?} geometry: {frame:?}"
        );
        Ok(())
    }
}

fn compare_blood(name: &str, scale: f32, rune: Option<(GraphInput, Image)>) -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let input = rune
        .as_ref()
        .map_or(&[][..], |(scene, _)| scene.bytes.as_slice());
    let mut reports = std::collections::BTreeMap::new();
    for backend in [Backend::Standard, Backend::Mesh, Backend::Metal] {
        let report = run_blood(name, scale, input, temp.path(), backend)?;
        reports.insert(backend, report);
    }
    let base = &reports[&Backend::Standard];
    // Boundary geometry comes from the desktop's real grouped call-map
    // layout. It has no Rune image, so compare to the SDK's analytic path.
    let boundary = GraphInput {
        bytes: Vec::new(),
        origin: [0., 0.],
        viewport: [base.width, base.height],
        nodes: base.cards,
        edges: base.edges,
        zoom: base.zoom,
    };
    let scene = rune.as_ref().map_or(&boundary, |(scene, _)| scene);
    let mut standard_crop = None;
    let standard = &base.frames;
    for (&backend, report) in &reports {
        let frames = &report.frames;
        anyhow::ensure!(
            (
                report.cards,
                report.edges,
                [report.width, report.height],
                report.zoom
            ) == (scene.nodes, scene.edges, scene.viewport, scene.zoom),
            "Mismatched {backend:?} scene"
        );
        anyhow::ensure!(
            report.peak > 0 && report.baseline > 0 && report.warm > 0,
            "Missing RSS sample"
        );
        println!(
            "{}",
            serde_json::json!({"workload":name,"scale":scale,"renderer":backend.name(),
            "rss_bytes":{"before_frames":report.baseline,"after_frames":report.warm,"peak":report.peak}})
        );
        for (index, (a, b)) in standard.iter().zip(frames).enumerate() {
            anyhow::ensure!(
                (a.strokes, a.arrows, a.cards) == (b.strokes, b.arrows, b.cards),
                "{name} {scale}x {backend:?} frame {}: renderer primitive totals differ",
                index + 10
            );
        }
        let renderer = backend.name();
        if name == "dense" && backend == Backend::Standard {
            for stage in ["fit", "reading", "drag", "transition", "reduced"] {
                let capture = temp.path().join(format!("workspace-{stage}.png"));
                let frame = Image::read_png(&capture).map_err(anyhow::Error::msg)?;
                anyhow::ensure!(
                    frame.width == (1900.0 * scale) as u32
                        && frame.height == (1100.0 * scale) as u32,
                    "Unexpected workspace size at {stage}"
                );
                if stage == "fit" {
                    check_workspace_edges(&frame, scale as usize)?;
                }
                if let Some(dir) = std::env::var_os("CODECALLNAVIGATOR_FIDELITY_CAPTURES") {
                    std::fs::create_dir_all(&dir)?;
                    std::fs::copy(
                        capture,
                        Path::new(&dir).join(format!("workspace-{stage}-{scale}x.png")),
                    )?;
                }
            }
        }
        let capture = temp.path().join(format!("{renderer}.png"));
        let full = Image::read_png(&capture).map_err(anyhow::Error::msg)?;
        let crop = scene.crop(
            &full,
            [0., 0.],
            scale,
            &format!("blood-{name}-{renderer}-{scale}x"),
        )?;
        let pixels = if let Some((_, reference)) = &rune {
            compare_pixels(reference, &crop)
        } else {
            let comparison = compare_pixels(standard_crop.as_ref().unwrap_or(&crop), &crop);
            if backend == Backend::Standard {
                standard_crop = Some(crop);
            }
            comparison
        };
        report_blood(name, scale, scene, backend, frames, pixels)?;
    }
    Ok(())
}

// At Fit the 720pt fixture is centered on x=940 with zoom 1.2. The
// empty strip between the source and targets contains only the three
// connectors. A successful upload alone cannot detect an opaque parent.
fn check_workspace_edges(image: &Image, scale: usize) -> anyhow::Result<()> {
    // Sample the empty panes and the trailing whitespace in a method row.
    // These surfaces must cover the transparent Metal viewport in light mode.
    for (x, y, expected) in [
        (140, 540, [250, 249, 247]),
        (1750, 540, [250, 249, 247]),
        (793, 384, [243, 242, 239]),
    ] {
        let start = (y * image.width as usize + x) * scale * 3;
        let actual = &image.rgb[start..start + 3];
        anyhow::ensure!(
            actual
                .iter()
                .zip(expected)
                .all(|(&a, b)| a.abs_diff(b) <= 2),
            "Wrong light workspace surface at ({x}, {y}) at {scale}x: {actual:?}"
        );
    }
    let mut direct = 0;
    let mut reference = 0;
    let mut uncertain = 0;
    for y in 300 * scale..700 * scale {
        for x in 841 * scale..934 * scale {
            let at = (y * image.width as usize + x) * 3;
            let [r, g, b] = image.rgb[at..at + 3] else {
                unreachable!()
            };
            if y < 470 * scale && r < 225 && r.abs_diff(b) < 25 {
                direct += 1;
            }
            if b.saturating_sub(g) > 30 && b > r {
                reference += 1;
            }
            if r.saturating_sub(b) > 40 && r > g {
                uncertain += 1;
            }
        }
    }
    anyhow::ensure!(
        direct >= 10 && reference >= 10 && uncertain >= 10,
        "Workspace connector pixels at {scale}x: direct {direct}, reference {reference}, uncertain {uncertain}"
    );
    Ok(())
}

fn run_blood(
    name: &str,
    scale: f32,
    input: &[u8],
    path: &Path,
    backend: Backend,
) -> anyhow::Result<BloodFrames> {
    let binary = std::path::PathBuf::from(
        std::env::var_os("CARGO_TARGET_DIR")
            .ok_or_else(|| anyhow::anyhow!("Missing isolated benchmark target"))?,
    )
    .join("ui-graph");
    let mut child = Command::new(binary)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("vendor/rune/crates/rune/assets"))
        .arg(scale.to_string())
        .arg(path)
        .arg(backend.name())
        .arg(name)
        .env("BLOOD_UI_METAL_TRACE", "10")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let write = child
        .stdin
        .take()
        .expect("piped graph input")
        .write_all(input);
    // Reap the child even if it rejected the scene before draining stdin.
    let output = child.wait_with_output()?;
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    anyhow::ensure!(
        output.status.success(),
        "Blood {name} {scale}x: {} {diagnostic}",
        output.status
    );
    write?;
    check_trace(name, scale, backend, &diagnostic)?;
    let report: BloodFrames = serde_json::from_slice(&output.stdout)?;
    anyhow::ensure!(
        report.mesh == (backend == Backend::Mesh) && report.metal == (backend == Backend::Metal),
        "Unexpected backend for {backend:?} {name} {scale}x"
    );
    anyhow::ensure!(
        report.frames.len() == 30,
        "Missing measured {backend:?} frames for {name} {scale}x"
    );
    Ok(report)
}

fn check_trace(name: &str, scale: f32, backend: Backend, diagnostic: &str) -> anyhow::Result<()> {
    let mut traced = [0u64; 2];
    let mut glyphs = [0u64; 2];
    for line in diagnostic.lines() {
        anyhow::ensure!(
            !line.contains("glyph cache or raster limit reached")
                && !line.contains("could not allocate frame storage")
                && !line.contains("offscreen frame timed out"),
            "Blood {name} {scale}x renderer failure: {line}"
        );
        if line.starts_with("ui metal trace:") {
            anyhow::ensure!(
                line.split_whitespace().any(|f| f == "drops=0"),
                "Blood {name} {scale}x: {line}"
            );
            if line.split_whitespace().any(|f| f == "offscreen=1") {
                let count = line
                    .split_whitespace()
                    .find_map(|f| f.strip_prefix("n="))
                    .ok_or_else(|| anyhow::anyhow!("Missing Metal trace frame count"))?;
                let window = match line.split_whitespace().find_map(|f| f.strip_prefix("win=")) {
                    Some("1") => 0,
                    Some("2") => 1,
                    _ => anyhow::bail!("Unexpected replay window: {line}"),
                };
                traced[window] += count.parse::<u64>()?;
                let emitted = line
                    .split_whitespace()
                    .find_map(|f| f.strip_prefix("emitted_glyphs="))
                    .ok_or_else(|| anyhow::anyhow!("Missing Metal glyph trace"))?
                    .parse::<u64>()?;
                let runs = line
                    .split_whitespace()
                    .find_map(|f| f.strip_prefix("base_runs="))
                    .ok_or_else(|| anyhow::anyhow!("Missing Metal text run trace"))?
                    .parse::<u64>()?;
                anyhow::ensure!(
                    runs == 0 || emitted > 0,
                    "No glyphs from {runs} runs: {line}"
                );
                glyphs[window] += emitted;
            }
            println!("{line}");
        }
    }
    anyhow::ensure!(
        traced
            == [
                10 + 30 + 2,
                match (backend, name) {
                    (Backend::Standard, "dense") => 10,
                    (Backend::Standard, _) => 5,
                    _ => 0,
                }
            ]
            && glyphs[0] > 0
            && (traced[1] == 0 || glyphs[1] > 0),
        "Incomplete native Metal drop diagnostics for {name} at {scale}x: {traced:?} frames, {glyphs:?} glyphs"
    );
    Ok(())
}

fn report_blood(
    name: &str,
    scale: f32,
    scene: &GraphInput,
    backend: Backend,
    frames: &[BloodSample],
    pixels: serde_json::Value,
) -> anyhow::Result<()> {
    let renderer = backend.name();
    let mut encoded = [0u64; 4];
    let mut complete = Vec::new();
    let mut update = Vec::new();
    let (mut strokes, mut arrows, mut cards) = (0u64, 0u64, 0u64);
    for frame in frames {
        backend.validate(frame)?;
        encoded[0] += frame.encoded_strokes;
        encoded[1] += frame.encoded_tris;
        encoded[2] += frame.encoded_quads;
        encoded[3] += frame.encoded_runs;
        update.push(frame.update_ns as f64 / 1e6);
        complete.push(frame.complete_ns as f64 / 1e6);
        strokes += frame.strokes;
        arrows += frame.arrows;
        cards += frame.cards;
    }
    anyhow::ensure!(
        strokes > 0
            && arrows > 0
            && cards > 0
            && (backend == Backend::Mesh || encoded[0] > 0)
            && encoded[1] > 0
            && encoded[2] > 30
            && encoded[3] > 0,
        "Empty Blood {renderer} {name} workload"
    );
    println!(
        "{}",
        serde_json::json!({
            "workload":name,"scale":scale,"renderer":format!("blood-{renderer}"),
            "scope":"blood-graph-only","frame_10_reference":if name=="boundary" {"blood-standard"} else {"rune"},"frame_10_crop":pixels,
            "mean_encoded":{"strokes":encoded[0]/30,"triangles":encoded[1]/30,"quads":encoded[2]/30,"runs":encoded[3]/30},
            "canvas_pt":scene.viewport,"nodes":scene.nodes,"edges":scene.edges,"zoom":scene.zoom,
            "warmup":10,"frames":30,"update_ms":stats(update),"gpu_complete_frame_ms":stats(complete),
            "mean_segments":strokes/30,"mean_arrows":arrows/30,"mean_cards":cards/30
        })
    );

    Ok(())
}

fn renderer_diagnostics(
    runtime: &rune::Runtime<app::State>,
    renderer: &rune::render::Renderer,
    workload: &str,
    nodes: usize,
) -> serde_json::Value {
    let layers = renderer.layer_stats();
    if workload == "dense" {
        // Fixed shell overlays may isolate paint. Scaling layers with the 300
        // graph cards would reintroduce the measured GPU regression.
        assert!(
            layers.targets < nodes / 10,
            "per-card GPU layer regression: {layers:?}"
        );
    }
    let mut kinds = std::collections::BTreeMap::new();
    for instance in &runtime.instances {
        *kinds.entry(instance.params[1] as u32).or_insert(0usize) += 1;
    }
    serde_json::json!({"surfaces": runtime.surfaces.len(), "layers": {
        "targets": layers.targets, "bytes": layers.bytes,
        "extra_passes": layers.extra_passes, "allocations": layers.allocations},
        "instance_kinds": kinds})
}

fn stats(mut times: Vec<f64>) -> serde_json::Value {
    times.sort_by(f64::total_cmp);
    serde_json::json!({"median":times[times.len()/2],"p95":times[times.len()*95/100],"max":times[times.len()-1]})
}

fn runtime(name: &str, scale: f32) -> anyhow::Result<rune::Runtime<app::State>> {
    let mut state = app::State::fixture();
    match name {
        "dense" => canvas_fixture::install(&mut state),
        _ => canvas_fixture::saved(&mut state),
    }
    anyhow::ensure!(state.warning.is_empty(), "{}", state.warning);
    anyhow::ensure!(!state.graph_view.edges.is_empty(), "empty graph");
    let mut rt = rune::Runtime::new(
        state,
        view::view,
        (1900.0, 1100.0),
        rune::Env::new(true, scale),
    );
    rt.poll = Some(jobs::poll);
    rt.settle_all();
    rt.frame(0.0);
    Ok(rt)
}
