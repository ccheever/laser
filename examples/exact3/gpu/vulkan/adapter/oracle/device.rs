use ash::{ext, khr, vk};
use std::{
    ffi::{CStr, c_char},
    io::Write,
};
include!("gv_choose.inc");
include!("gv_mask.inc");

#[derive(Clone, Copy, PartialEq)]
enum Path {
    Legacy,
    Core,
    Extension,
}
#[derive(Clone, Copy, PartialEq)]
enum SurfacePlatform {
    Headless,
    Window,
}
struct Instance {
    platform: Option<SurfacePlatform>,
    fixed_fifo: bool,
}
struct Profile {
    api_version: u32,
    rendering: Path,
    render_pass2: Path,
    barriers: Path,
    copies: Path,
    completion: Path,
    vertex_binding: Path,
    feedback: Path,
    maintenance5: bool,
    robustness2: bool,
    independent_blend: bool,
    indirect_first_instance: bool,
    sampler_anisotropy: bool,
    full_draw_index: bool,
    texture_compression_astc: bool,
    texture_compression_bc: bool,
    texture_compression_etc2: bool,
}
impl Profile {
    // The core profile replay separately compares the extension prefix.
    fn extensions<M>(&self) -> Vec<*const c_char> {
        vec![]
    }
}
enum Capability {
    ShaderF16 = 16,
    TextureCompressionAstc = 32,
    TextureCompressionBc = 64,
    TextureCompressionEtc2 = 128,
}
struct Capabilities(u64);
impl Capabilities {
    fn has(&self, c: Capability) -> bool {
        self.0 & c as u64 != 0
    }
}
struct Adapter {
    family: u32,
    present_fences: bool,
}
impl Adapter {
    fn plan<M>(&self, instance: &Instance, p: &Profile, requested: Capabilities) -> [u64; 4] {
        include!("gv_create.inc")
    }
}
fn inspect(info: &vk::DeviceCreateInfo<'_>, extensions: &[*const c_char]) -> [u64; 4] {
    // SAFETY: The original construction keeps these records, feature
    // chain and static extension names alive until this call returns.
    let (features, queue) = unsafe { (*info.p_enabled_features, *info.p_queue_create_infos) };
    assert_eq!((info.queue_create_info_count, queue.queue_count), (1, 1));
    assert_eq!(unsafe { *queue.p_queue_priorities }, 1.0);
    let flags: [u32; 55] = unsafe { std::mem::transmute(features) };
    let core = flags
        .iter()
        .enumerate()
        .fold(0, |a, (i, &v)| a | ((v as u64) << i));
    let names = [
        khr::shader_float16_int8::NAME,
        khr::_16bit_storage::NAME,
        khr::swapchain::NAME,
        ext::swapchain_maintenance1::NAME,
    ];
    let suffix = extensions.iter().fold(0, |a, &ptr| {
        let s = unsafe { CStr::from_ptr(ptr) };
        16 * a + 1 + names.iter().position(|&n| n == s).unwrap() as u64
    });
    [core, mask(info), suffix, queue.queue_family_index as u64]
}
fn maintenance(
    instance: &Instance,
    on: bool,
    n: u32,
    make: Result<(), vk::Result>,
    available: Result<(), vk::Result>,
    trace: &mut Vec<u32>,
) -> Result<(bool, bool), String> {
    let maintenance1 =
        vk::PhysicalDeviceSwapchainMaintenance1FeaturesEXT::default().swapchain_maintenance1(on);
    include!("gv_head.inc")
}
fn start(out: &mut std::fs::File, q: &[u64]) {
    writeln!(
        out,
        "start {}",
        q.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
    )
    .unwrap();
}
fn step(out: &mut std::fs::File, q: &mut [u64], status: u32, op: u32, fields: &[(usize, u64)]) {
    assert_eq!(
        runtime_bridge::gv_device_next(q, status, 0).unwrap(),
        op,
        "request mismatch {q:?}"
    );
    assert_eq!(q[0], op as u64);
    for &(i, x) in fields {
        assert_eq!(q[i], x, "field {i}, {q:?}")
    }
    writeln!(
        out,
        "step {status}|0|{op}|{}.",
        fields
            .iter()
            .map(|(i, v)| format!("{i}={v}"))
            .collect::<Vec<_>>()
            .join(",")
    )
    .unwrap();
}
fn pack(s: &str) -> Vec<u64> {
    s.as_bytes()
        .chunks(8)
        .map(|c| {
            let mut b = [0; 8];
            b[..c.len()].copy_from_slice(c);
            u64::from_le_bytes(b)
        })
        .collect()
}
#[test]
fn device_plans() {
    let mut file = std::fs::File::create(std::env::var_os("GV_FLOW").unwrap()).unwrap();
    let out = &mut file;
    let mut seed = 0x6173009u32;
    for i in 0..384 {
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed >> 16
        };
        let mut q = vec![0; 36];
        q[0] = 1;
        q[1] = [4198400, 4202495, 4202496, 4206592][i % 4];
        for v in &mut q[2..9] {
            *v = (next() % 3) as u64
        }
        for v in &mut q[9..26] {
            *v = (next() % 2) as u64
        }
        q[26] = (next() & 240) as u64;
        q[27] = (next() % 2) as u64;
        q[28] = (next() % 2) as u64;
        q[29] = next() as u64;
        let path = |j: usize| [Path::Legacy, Path::Core, Path::Extension][q[j] as usize];
        let p = Profile {
            api_version: q[1] as u32,
            rendering: path(2),
            render_pass2: path(3),
            barriers: path(4),
            copies: path(5),
            completion: path(6),
            vertex_binding: path(7),
            feedback: path(8),
            maintenance5: q[9] != 0,
            robustness2: q[10] != 0,
            independent_blend: q[12] != 0,
            indirect_first_instance: q[13] != 0,
            sampler_anisotropy: q[14] != 0,
            full_draw_index: q[18] != 0,
            texture_compression_astc: q[19] != 0,
            texture_compression_bc: q[20] != 0,
            texture_compression_etc2: q[21] != 0,
        };
        let instance = Instance {
            platform: (q[27] != 0).then_some(SurfacePlatform::Window),
            fixed_fifo: false,
        };
        let adapter = Adapter {
            family: q[29] as u32,
            present_fences: q[28] != 0,
        };
        let [features, chain, suffix, family] =
            adapter.plan::<()>(&instance, &p, Capabilities(q[26]));
        let load = include!("gv_load.inc");
        let loaders = load
            .into_iter()
            .enumerate()
            .fold(0, |a, (i, x)| a | ((x as u64) << i));
        start(out, &q);
        step(
            out,
            &mut q,
            0,
            90,
            &[
                (30, features),
                (31, chain),
                (32, suffix),
                (33, loaders),
                (34, (p.feedback == Path::Extension) as u64),
                (35, family),
            ],
        );
    }
    for platform in [
        None,
        Some(SurfacePlatform::Window),
        Some(SurfacePlatform::Headless),
    ] {
        for bits in 0..16 {
            for n in [0, 1, 8] {
                let on = bits & 1 != 0;
                let instance = Instance {
                    platform,
                    fixed_fifo: bits & 2 != 0,
                };
                let fail = |mask| {
                    if bits & mask == 0 {
                        Ok(())
                    } else {
                        Err(vk::Result::ERROR_OUT_OF_DEVICE_MEMORY)
                    }
                };
                let mut trace = vec![];
                let answer = maintenance(&instance, on, n, fail(4), fail(8), &mut trace);
                let mut q = vec![
                    2,
                    on as u64,
                    (platform == Some(SurfacePlatform::Headless)) as u64,
                    instance.fixed_fifo as u64,
                    n as u64,
                    0,
                    0,
                    0,
                    0,
                ];
                start(out, &q);
                let mut status = 0;
                for op in trace {
                    step(out, &mut q, status, op, &[]);
                    status = match op {
                        31 => fail(4).is_err() as u32,
                        32 => fail(8).is_err() as u32,
                        _ => 0,
                    };
                }
                match answer {
                    Ok((fixed, present)) => step(
                        out,
                        &mut q,
                        status,
                        90,
                        &[(5, fixed as u64), (6, present as u64)],
                    ),
                    Err(e) if e.starts_with("probe headless maintenance") => {
                        step(out, &mut q, status, 91, &[])
                    }
                    Err(e) => {
                        assert!(e.starts_with("query headless maintenance"));
                        step(out, &mut q, status, 92, &[])
                    }
                }
            }
        }
    }
    for count in 0..=5 {
        for size in 0..=15 {
            let mut q = vec![3, count, 0, 0];
            let mut choices = vec![];
            for i in 0..count {
                let reason = if i % 2 == 0 {
                    "x".repeat(size)
                } else {
                    "λ\0β".into()
                };
                q.push(reason.len() as u64);
                q.extend(pack(&reason));
                choices.push((vk::PhysicalDeviceType::CPU, Err::<(), String>(reason)));
            }
            let text = choose(choices).unwrap_err();
            let end = q.len();
            q[2] = end as u64;
            let mut fields = vec![(3, text.len() as u64)];
            for word in pack(&text) {
                fields.push((q.len(), word));
                q.push(u64::MAX)
            }
            start(out, &q);
            step(out, &mut q, 0, 90, &fields);
            if count == 0 {
                break;
            }
        }
    }
}
