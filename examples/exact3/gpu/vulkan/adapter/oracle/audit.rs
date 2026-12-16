use ash::vk;
use std::io::Write;
#[path = "../src/ffi/model.rs"]
mod model;
mod profile_tests {
    pub const VULKAN_11_API: u32 = vk::make_api_version(0, 1, 1, 128);
    use super::vk;
    pub fn restriction() -> Option<String> {
        None
    }
}
mod trace {
    pub fn injected() {}
}
#[derive(Clone, Copy, PartialEq)]
enum Path {
    Legacy,
    Core,
}
mod resources {
    pub struct Image {
        pub format: ash::vk::Format,
    }
    pub struct Group {
        pub linear_sampler: bool,
        pub images: Vec<Image>,
    }
}
mod convert {
    pub fn format(f: ash::vk::Format) -> ash::vk::Format {
        f
    }
}

type Catalog = Vec<(u64, String)>;
fn key(tag: u64, index: usize) -> u64 {
    tag | (index as u64) << 32
}
fn check(file: &mut std::fs::File, op: u64, data: &[u64], labels: Catalog, bytes: Option<u64>) {
    let selected = model::selected();
    let mut q = vec![
        op,
        selected.map_or(4, |x| x as u64),
        4 + data.len() as u64,
        0,
    ];
    q.extend_from_slice(data);
    // The catalog names possible messages, never their presence or order.
    // Only the original model's drain determines which events to expect.
    let events = model::take_violations();
    assert!(model::take_violations().is_empty());
    let mut fields = vec![(3, events.len() as u64)];
    if let Some(size) = bytes {
        if selected.is_some() {
            fields.push((11, size))
        }
    }
    for text in events {
        let prefix = format!("{:?}: ", selected.unwrap());
        let name = text.strip_prefix(&prefix).unwrap();
        let matches: Vec<_> = labels.iter().filter(|(_, s)| s == name).collect();
        assert_eq!(matches.len(), 1, "label {text} in {labels:?}");
        fields.push((q.len(), matches[0].0));
        q.push(0);
    }
    writeln!(
        file,
        "start {}",
        q.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
    )
    .unwrap();
    assert_eq!(
        runtime_bridge::gv_audit_next(&mut q, 0, 0).unwrap(),
        90,
        "request mismatch {q:?}"
    );
    assert_eq!(q[0], 90);
    for &(i, value) in &fields {
        assert_eq!(q[i], value, "field {i} in {q:?}")
    }
    writeln!(
        file,
        "step 0|0|90|{}.",
        fields
            .iter()
            .map(|(i, v)| format!("{i}={v}"))
            .collect::<Vec<_>>()
            .join(",")
    )
    .unwrap();
}

fn pipeline(
    file: &mut std::fs::File,
    samples: vk::SampleCountFlags,
    blend_change: usize,
    n: usize,
    nb: usize,
    stride: u32,
    offset: u32,
    fmt: vk::Format,
) {
    use vk::{Format as F, FormatFeatureFlags as Feat};
    let mut blends = [vk::PipelineColorBlendAttachmentState::default().blend_enable(true); 2];
    match blend_change {
        1 => blends[1].blend_enable = 0,
        2 => blends[1].color_write_mask = vk::ColorComponentFlags::R,
        3 => blends[1].src_color_blend_factor = vk::BlendFactor::ONE,
        4 => blends[1].dst_color_blend_factor = vk::BlendFactor::ONE,
        _ => {}
    }
    let targets = [F::R8_UNORM, F::R16G16B16A16_SFLOAT];
    let targets = &targets[..if blend_change == 4 { 1 } else { 2 }];
    let depth = match blend_change {
        0 => None,
        1 => Some(F::R8_UNORM),
        _ => Some(F::D32_SFLOAT),
    };
    let mut bindings: Vec<_> = (0..nb)
        .map(|i| {
            vk::VertexInputBindingDescription::default()
                .binding(i as u32)
                .stride(stride)
        })
        .collect();
    if nb >= 2 {
        bindings[1].binding = 0;
        bindings[1].stride = 5
    }
    let attrs: Vec<_> = (0..n)
        .map(|i| {
            vk::VertexInputAttributeDescription::default()
                .binding(if i == 0 { 0 } else { 55 })
                .format(fmt)
                .offset(offset + i as u32 * 4)
        })
        .collect();
    let blend = vk::PipelineColorBlendStateCreateInfo::default().attachments(&blends);
    let ms = vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(samples);
    let vertex = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(&bindings)
        .vertex_attribute_descriptions(&attrs);
    let info = vk::GraphicsPipelineCreateInfo::default()
        .color_blend_state(&blend)
        .multisample_state(&ms)
        .vertex_input_state(&vertex);
    model::pipeline(&info, targets, depth);
    let mut labels = vec![];
    let mut data = vec![
        samples.as_raw() as u64,
        depth.map_or(1 << 32, |x| x.as_raw() as u64),
        blends.len() as u64,
        targets.len() as u64,
        nb as u64,
        n as u64,
    ];
    for b in &blends {
        data.extend([
            b.blend_enable as u64,
            b.color_write_mask.as_raw() as u64,
            b.src_color_blend_factor.as_raw() as u64,
            b.dst_color_blend_factor.as_raw() as u64,
        ])
    }
    for (i, f) in targets.iter().enumerate() {
        data.push(f.as_raw() as u64);
        let needs = if blends[i].blend_enable != 0 {
            Feat::COLOR_ATTACHMENT | Feat::COLOR_ATTACHMENT_BLEND
        } else {
            Feat::COLOR_ATTACHMENT
        };
        labels.push((
            key(7, i),
            format!("pipeline target {f:?} without {needs:?}"),
        ));
        labels.push((key(8, i), format!("pipeline target {f:?} with {samples:?}")));
    }
    labels.push((9, "unequal target blend without independentBlend".into()));
    if let Some(f) = depth {
        labels.push((10, format!("pipeline depth {f:?} with {samples:?}")))
    }
    labels.push((11, "vertex input counts".into()));
    for b in &bindings {
        data.extend([b.binding as u64, b.stride as u64])
    }
    for (i, a) in attrs.iter().enumerate() {
        data.extend([a.binding as u64, a.format.as_raw() as u64, a.offset as u64]);
        let step = bindings
            .iter()
            .find(|b| b.binding == a.binding)
            .map_or(0, |b| b.stride);
        labels.push((
            key(12, i),
            format!(
                "vertex attribute {:?} at {} stride {step}",
                a.format, a.offset
            ),
        ));
    }
    check(file, 4, &data, labels, None);
}

#[test]
fn scripted_audit() {
    use vk::{Format as F, FormatFeatureFlags as B, ImageUsageFlags as U, SampleCountFlags as S};
    let mut file = std::fs::File::create(std::env::var_os("GV_FLOW").unwrap()).unwrap();
    let out = &mut file;
    for selection in model::MODELS.into_iter().map(Some).chain([None]) {
        model::select(selection);
        for mask in [0, 1, 2, 8, 1024, 1 << 54, (1u64 << 55) - 1] {
            let bits: [u32; 55] = std::array::from_fn(|i| ((mask >> i) & 1) as u32);
            // SAFETY: PhysicalDeviceFeatures consists of 55 VkBool32 fields.
            let features =
                unsafe { std::mem::transmute::<[u32; 55], vk::PhysicalDeviceFeatures>(bits) };
            model::device(&features);
            check(
                out,
                1,
                &[mask],
                (0..55)
                    .map(|i| (key(1, i), format!("device feature {i} enabled but absent")))
                    .collect(),
                None,
            );
        }
        for f in [
            F::R8_UNORM,
            F::R16G16B16A16_SFLOAT,
            F::D32_SFLOAT,
            F::R32_UINT,
            F::R8G8B8A8_UNORM,
        ] {
            for (w, h, l, s, usage, needs) in [
                (4096, 4096, 16, S::TYPE_1, U::SAMPLED, B::SAMPLED_IMAGE),
                (
                    4097,
                    1,
                    1,
                    S::TYPE_4,
                    U::COLOR_ATTACHMENT,
                    B::COLOR_ATTACHMENT,
                ),
                (
                    1,
                    4097,
                    1,
                    S::TYPE_2,
                    U::DEPTH_STENCIL_ATTACHMENT,
                    B::DEPTH_STENCIL_ATTACHMENT,
                ),
                (
                    4096,
                    4096,
                    33,
                    S::TYPE_4,
                    U::SAMPLED | U::COLOR_ATTACHMENT,
                    B::SAMPLED_IMAGE | B::COLOR_ATTACHMENT,
                ),
                (
                    4096,
                    4096,
                    32,
                    S::TYPE_2,
                    U::TRANSFER_SRC | U::TRANSFER_DST,
                    B::TRANSFER_SRC | B::TRANSFER_DST,
                ),
                (4096, 4096, 32, S::TYPE_1, U::empty(), B::empty()),
            ] {
                let extent = vk::Extent3D {
                    width: w,
                    height: h,
                    depth: 7,
                };
                let info = vk::ImageCreateInfo::default()
                    .format(f)
                    .usage(usage)
                    .samples(s)
                    .extent(extent)
                    .array_layers(l);
                model::image(&info);
                let size = w as u64
                    * h as u64
                    * l as u64
                    * s.as_raw() as u64
                    * match f {
                        F::R8_UNORM => 1,
                        F::R16G16B16A16_SFLOAT => 8,
                        _ => 4,
                    };
                check(
                    out,
                    2,
                    &[
                        f.as_raw() as u64,
                        usage.as_raw() as u64,
                        s.as_raw() as u64,
                        w as u64,
                        h as u64,
                        7,
                        l as u64,
                        0,
                    ],
                    vec![
                        (2, format!("image {f:?} without {needs:?}")),
                        (3, format!("image {f:?} with {s:?}")),
                        (4, format!("image of {size} bytes, {extent:?}")),
                    ],
                    Some(size),
                );
            }
        }
        for path in [Path::Legacy, Path::Core] {
            for samples in [S::TYPE_1, S::TYPE_2, S::TYPE_4] {
                let mut data = vec![(path == Path::Core) as u64];
                let mut labels = vec![(5, "second-generation render pass constructor".into())];
                let attachments: Vec<_> = [
                    F::R8_UNORM,
                    F::D32_SFLOAT,
                    F::R16G16B16A16_SFLOAT,
                    F::R32_UINT,
                ]
                .into_iter()
                .enumerate()
                .map(|(i, f)| {
                    let layout = if i == 1 {
                        vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL
                    } else {
                        vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL
                    };
                    data.extend([
                        f.as_raw() as u64,
                        samples.as_raw() as u64,
                        layout.as_raw() as u64,
                    ]);
                    labels.push((
                        key(6, i),
                        format!("render pass attachment {f:?} {samples:?}"),
                    ));
                    vk::AttachmentDescription::default()
                        .format(f)
                        .samples(samples)
                        .final_layout(layout)
                })
                .collect();
                model::render_pass(&attachments, path);
                check(out, 3, &data, labels, None);
            }
        }
        for change in 0..5 {
            for samples in [S::TYPE_1, S::TYPE_2, S::TYPE_4] {
                for (n, nb, stride, offset, fmt) in [
                    (0, 0, 0, 0, F::R32_UINT),
                    (2, 2, 2048, 2044, F::R32G32B32_SFLOAT),
                    (1, 1, 2052, 0, F::R32_UINT),
                    (1, 1, 7, 0, F::R32_UINT),
                    (1, 0, 0, 1, F::R32_UINT),
                    (1, 1, 1, 2047, F::R8G8B8A8_UNORM),
                    (1, 1, 2049, 2048, F::R8G8B8A8_UNORM),
                    (1, 1, 4, 0, F::D32_SFLOAT),
                    (1, 17, 4, 0, F::R32_UINT),
                    (17, 0, 0, 0, F::R32_UINT),
                ] {
                    pipeline(out, samples, change, n, nb, stride, offset, fmt)
                }
            }
        }
        for kind in [
            vk::IndexType::UINT16,
            vk::IndexType::UINT32,
            vk::IndexType::UINT8_EXT,
        ] {
            model::index(kind);
            check(
                out,
                5,
                &[kind.as_raw() as u64],
                vec![(13, "32-bit indices without fullDrawIndexUint32".into())],
                None,
            );
        }
        for linear in [0, 1, 2, 4, 8] {
            for n in 0..=4 {
                let mut labels = vec![];
                let mut data = vec![];
                let groups: Vec<_> = [
                    None,
                    Some(F::R32_UINT),
                    Some(F::D32_SFLOAT),
                    Some(F::R8_UNORM),
                ]
                .into_iter()
                .take(n)
                .enumerate()
                .map(|(i, f)| {
                    let on = linear & (1 << i) != 0;
                    data.extend([on as u64, f.map_or(1 << 32, |v| v.as_raw() as u64)]);
                    if let Some(v) = f {
                        labels.push((
                            key(14, i),
                            format!("linear sampler beside {v:?} without linear filtering"),
                        ))
                    }
                    resources::Group {
                        linear_sampler: on,
                        images: f
                            .into_iter()
                            .map(|format| resources::Image { format })
                            .collect(),
                    }
                })
                .collect();
                model::sampling(groups.iter());
                check(out, 6, &data, labels, None);
            }
        }
    }
}
