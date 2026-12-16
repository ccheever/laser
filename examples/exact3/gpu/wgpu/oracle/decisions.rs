// Compiled inside upload.rs in two scratch workspaces. Observe only the
// adapter's externally visible answers, published slots and staging loans.
#[test]
fn portable_answers() {
    use crate::{convert as cv, surfaces::{CanvasGot, CanvasStep, canvas_step}};
    use exact_gpu_device as d;
    macro_rules! emit {
        ($key:ident, $answer:expr) => { println!("ANSWER {} {:?}", stringify!($key), $answer) };
    }
    emit!(callback, callback_probe::observe());
    emit!(canvas_descriptor, canvas_config(Size{width:79,height:33}));
    emit!(format, cv::format(d::Format::Rgba8Unorm));
    emit!(compare, cv::compare(d::Compare::Always));
    emit!(topology, cv::topology(d::Topology::TriangleList));
    emit!(vertex, cv::vertex(d::VertexFormat::Float32));
    emit!(step, cv::step(d::VertexStep::Vertex));
    emit!(front, cv::front(d::FrontFace::Cw));
    emit!(index, cv::index(d::IndexFormat::Uint16));
    emit!(filter, cv::filter(d::Filter::Nearest));
    emit!(mipmap, cv::mipmap(d::Filter::Nearest));
    emit!(address, cv::address(d::AddressMode::Repeat));
    emit!(store, cv::store(d::Store::Store));
    emit!(stencil, cv::stencil(&d::StencilFace {
        compare: d::Compare::Less, fail: d::StencilOp::Replace,
        depth_fail: d::StencilOp::Zero, pass: d::StencilOp::IncrementClamp,
    }));
    emit!(blend, cv::blend(&d::BlendComponent {
        src: d::BlendFactor::Src, dst: d::BlendFactor::OneMinusDstAlpha,
        operation: d::BlendOp::Subtract,
    }));
    emit!(binding, cv::binding(&d::BindingLayout {
        binding: u32::MAX, visibility: d::Stages::Compute, kind: d::BindingKind::TextureUint,
    }));
    emit!(samples, cv::samples(d::SampleCount::One));
    emit!(texture_usage, cv::texture_usage(d::TextureUsage(63)));
    emit!(buffer_usage, cv::buffer_usage(d::BufferUsage(127)));
    emit!(features, cv::features(d::Capabilities(0), wgpu::Features::all()));
    emit!(feature_error, cv::features(d::Capabilities(2048), wgpu::Features::empty()));
    let mut configured = false;
    let action = canvas_step(CanvasGot::Success(7), || configured = true);
    emit!(canvas, (action, configured));
    let other = canvas_step(CanvasGot::<u32>::Other("Timeout".into()), || {});
    if let CanvasStep::Skip(_, fault) = other { emit!(surface_reason, fault); }
    emit!(meter, UploadBelt::new().pending());
}

#[test]
fn live_answers() {
    use exact_gpu_device::{Handle, Size, SurfaceId};
    let mut d = pollster::block_on(crate::WgpuDevice::new(Default::default())).unwrap();
    let id = SurfaceId(23);
    println!("ANSWER surface_edit {:?}", d.surface_edit(id, true));
    d.attach(id, Handle::new(3, 1), Size { width: 5, height: 7 }).unwrap();
    println!("ANSWER receipt {}", d.surfaces[&id].1.width);
    d.detach(id).unwrap();
    println!("ANSWER target {}", d.surfaces.contains_key(&id));

    let target = d.raw.create_buffer(&wgpu::BufferDescriptor {
        label: None, size: 16, usage: wgpu::BufferUsages::COPY_DST, mapped_at_creation: false,
    });
    d.resources.buffers.insert(0, target.clone());
    // Inspect the write request before any flush can consume it.
    let mut first = UploadBelt::new();
    first.write(&d.queue, 0, &target, 0, &[1,2,3,4]);
    println!("ANSWER feed {}", first.ops.len());
    println!("ANSWER copy {:?}", first.staged);
    d.seed_excess_upload(true);
    d.uploads.free = Vec::with_capacity(9);
    d.uploads.write(&d.queue, 0, &target, 0, &[1,2,3,4]);
    println!("ANSWER excess {}", d.uploads.ops.len());
    d.uploads.flush(&d.raw, &d.queue, &d.resources.buffers);
    println!("ANSWER flush {}", d.upload_submissions());
    println!("ANSWER pool {}", d.uploads.free.capacity());
    d.raw.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    d.uploads.reclaim();
    println!("ANSWER free {:?}", d.uploads.free.iter().map(|b| b.size()).collect::<Vec<_>>());
}
