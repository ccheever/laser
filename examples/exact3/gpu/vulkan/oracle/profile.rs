use super::*;
use crate::presentation_mode::{Paced, Plain};
use crate::profile::{Features, Profile};
use ash::{ext, google, khr};
use std::{cell::RefCell, ffi::CStr};

fn extension(name: &CStr) -> usize {
    [
        khr::dynamic_rendering::NAME,
        khr::create_renderpass2::NAME,
        khr::depth_stencil_resolve::NAME,
        khr::synchronization2::NAME,
        khr::copy_commands2::NAME,
        khr::timeline_semaphore::NAME,
        ext::extended_dynamic_state::NAME,
        ext::pipeline_creation_feedback::NAME,
        khr::maintenance5::NAME,
        ext::robustness2::NAME,
        google::display_timing::NAME,
        khr::swapchain::NAME,
        khr::shader_float16_int8::NAME,
        khr::_16bit_storage::NAME,
    ]
    .iter()
    .position(|&s| s == name)
    .unwrap()
}
fn pack(p: Profile) -> [u32; 25] {
    [
        p.api_version,
        p.rendering as _,
        p.render_pass2 as _,
        p.barriers as _,
        p.copies as _,
        p.completion as _,
        p.vertex_binding as _,
        p.feedback as _,
        p.maintenance5 as _,
        p.robustness2 as _,
        p.display_timing as _,
        p.independent_blend as _,
        p.indirect_first_instance as _,
        p.sampler_anisotropy as _,
        p.max_sampler_anisotropy as _,
        p.sample_count_two as _,
        p.astc_ldr as _,
        p.full_draw_index as _,
        p.texture_compression_astc as _,
        p.texture_compression_bc as _,
        p.texture_compression_etc2 as _,
        p.shader_f16 as _,
        p.timestamp_queries as _,
        p.timestamp_valid_bits,
        p.transient_attachments as _,
    ]
}

fn row<M: Mode>(out: &mut impl Write, args: [u32; 12]) {
    let [
        api,
        bits,
        exts,
        platform,
        _,
        maximum,
        color,
        depth,
        period,
        valid,
        sampler,
        requested,
    ] = args;
    let mut f = Features::default();
    let bit = |i: u32| (bits >> i) & 1;
    f.core.robust_buffer_access = bit(0);
    f.rendering.dynamic_rendering = bit(1);
    f.sync.synchronization2 = bit(2);
    f.timeline.timeline_semaphore = bit(3);
    f.vertices.extended_dynamic_state = bit(4);
    f.maintenance.maintenance5 = bit(5);
    f.robustness.robust_buffer_access2 = bit(6);
    f.core.independent_blend = bit(7);
    f.core.draw_indirect_first_instance = bit(8);
    f.core.sampler_anisotropy = bit(9);
    f.core.full_draw_index_uint32 = bit(10);
    f.core.texture_compression_astc_ldr = bit(11);
    f.core.texture_compression_bc = bit(12);
    f.core.texture_compression_etc2 = bit(13);
    f.float16_int8.shader_float16 = bit(14);
    f.storage16.storage_buffer16_bit_access = bit(15);
    f.storage16.uniform_and_storage_buffer16_bit_access = bit(16);
    f.has_lazily_allocated_heap = bit(17) != 0;
    f.timestamp_valid_bits = valid;
    let limits = vk::PhysicalDeviceLimits {
        max_sampler_anisotropy: f32::from_bits(maximum),
        framebuffer_color_sample_counts: vk::SampleCountFlags::from_raw(color),
        framebuffer_depth_sample_counts: vk::SampleCountFlags::from_raw(depth),
        timestamp_period: f32::from_bits(period),
        ..Default::default()
    };
    let platform = match platform {
        1 => Some(SurfacePlatform::Headless),
        2 => Some(SurfacePlatform::Xlib),
        3 => Some(SurfacePlatform::Wayland),
        4 => Some(SurfacePlatform::Android),
        _ => None,
    };
    let log = RefCell::new(Vec::new());
    let has = |s: &CStr| {
        let i = extension(s);
        log.borrow_mut().push(i);
        exts & (1 << i) != 0
    };
    let result = Profile::select::<M>(api, &f, has, &limits, platform);
    write!(out, "profile").unwrap();
    for word in args {
        write!(out, " {word}").unwrap();
    }
    write!(out, " {}", log.borrow().len()).unwrap();
    for x in log.into_inner() {
        write!(out, " {x}").unwrap();
    }
    let message = match result {
        Err(reason) => {
            write!(out, " 1").unwrap();
            reason.into()
        }
        Ok(p) => {
            write!(out, " 0").unwrap();
            for word in pack(p) {
                write!(out, " {word}").unwrap();
            }
            write!(
                out,
                " {} {}",
                p.supported_capabilities().0,
                p.clamp_anisotropy(sampler as u8)
            )
            .unwrap();
            for names in [p.extension_names::<Plain>(), p.extension_names::<Paced>()] {
                write!(out, " {}", names.len()).unwrap();
                for name in names {
                    write!(out, " {}", extension(name)).unwrap();
                }
            }
            assert_eq!(p.extensions::<M>().len(), p.extension_names::<M>().len());
            p.grant(Capabilities(requested)).err().unwrap_or_default()
        }
    };
    write!(out, " {}", message.len()).unwrap();
    for byte in message.bytes() {
        write!(out, " {byte}").unwrap();
    }
    writeln!(out).unwrap();
}

pub fn harvest(out: &mut impl Write) {
    let mut send = |args: [u32; 12]| {
        if args[4] == 0 {
            row::<Plain>(out, args)
        } else {
            row::<Paced>(out, args)
        }
    };
    let [v11, v12, v13] = [
        vk::API_VERSION_1_1,
        vk::API_VERSION_1_2,
        vk::API_VERSION_1_3,
    ];
    let all = (1 << 18) - 1;
    let listed = (1 << 14) - 1;
    let one = 1f32.to_bits();
    // profile.rs anisotropy, ASTC, float16, timestamp and lazy-heap tests.
    for (enabled, limit, req) in [
        (false, 16., 8),
        (true, 4., 16),
        (true, 4., 2),
        (true, 32., 16),
        (true, f32::NAN, 8),
    ] {
        send([
            v13,
            1 + ((enabled as u32) << 9),
            0,
            0,
            0,
            limit.to_bits(),
            0,
            0,
            0,
            0,
            req,
            0,
        ]);
    }
    for (bits, caps) in [(1, 32), (2049, 1056)] {
        send([v13, bits, 0, 0, 0, 0, 0, 0, 0, 0, 0, caps]);
    }
    let bits = 1 | 0x3f800;
    for (api, exts, lazy, caps) in [
        (v11, 0, true, 16),
        (v11, 0x3000, true, 16),
        (v12, 0, true, 16),
        (v12, 0, true, 504),
        (v12, 0, true, 2),
        (v12, 0, true, 4),
        (v12, 0, true, 512),
        (v12, 0, false, 8),
    ] {
        send([
            api,
            if lazy { bits } else { bits & !(1 << 17) },
            exts,
            0,
            0,
            0,
            0,
            0,
            one,
            64,
            1,
            caps,
        ]);
    }
    // Portable selection inputs from tests/support/profile_tests.rs.
    send([v11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    for api in [v11, v12, v13] {
        for exts in [128, 0] {
            send([api, 1, exts, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        }
    }
    for exts in [0, 1024, 2048, 3072] {
        send([v11, 1, exts, 4, 1, 0, 0, 0, 0, 0, 0, 0]);
    }
    for platform in 0..=4 {
        send([
            v11,
            1,
            listed,
            platform,
            (platform != 4) as _,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ]);
    }
    for api in [0, v11, v12 - 1, v12, v13 - 1, v13, u32::MAX] {
        for i in 0..=18 {
            send([
                api,
                all & !(1 << i),
                listed,
                4,
                1,
                4.75f32.to_bits(),
                2,
                2,
                one,
                32,
                5,
                4095,
            ]);
        }
        for i in 0..14 {
            send([api, all, listed ^ (1 << i), 4, 1, one, 2, 0, 0, 32, 0, 1]);
        }
    }
    for i in 0..=32 {
        send([
            v12,
            1,
            0,
            0,
            0,
            one,
            0,
            2,
            one,
            0,
            0,
            1u32.checked_shl(i).unwrap_or(u32::MAX),
        ]);
    }
    for f in [
        0,
        1,
        one - 1,
        one,
        one + 1,
        0x407fffff,
        0x40800000,
        0x417fffff,
        0x41800000,
        0x41800001,
        0x7f7fffff,
        0x7f800000,
        0xff800000,
        0x7fc00000,
        0x80000000,
        0x80000001,
        0xbf800000,
    ] {
        for v in [0, 1, 15, 16, 17, 255] {
            send([v13, all, listed, 4, 1, f, 3, 3, f, 1, v, 4095]);
        }
    }
    let mut x = 0x31415926u32;
    let mut rnd = || {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        x
    };
    for _ in 0..96 {
        send([
            [v11, v12, v13][rnd() as usize % 3],
            rnd() | 1,
            rnd(),
            rnd() % 5,
            rnd() >> 31,
            rnd(),
            rnd(),
            rnd(),
            rnd(),
            rnd() % 65,
            rnd() % 256,
            rnd(),
        ]);
    }
}
