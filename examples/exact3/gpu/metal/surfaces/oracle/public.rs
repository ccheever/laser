// This example is built twice, first with the stock library and then
// with the joined overlay. Only successful native reads become vectors.
use exact_gpu_device::{Capabilities, Format, SurfaceId};
use exact_gpu_metal::{MetalDevice, MetalSurfaceConfig, Session};
use objc2_quartz_core::CAMetalLayer;
include!("surface_inputs.rs");

fn main() {
    for mask in 0..8 {
        let s = Session {
            present: mask & 1 != 0,
            on_console: mask & 2 != 0,
            asleep: mask & 4 != 0,
        };
        let code = match s.unseen() {
            None => 0,
            Some("no window server session") => 1,
            Some("the session is not on the console") => 2,
            Some("the display is asleep") => 3,
            _ => unreachable!(),
        };
        println!(
            "gm_surfaces_unseen(present: {}, console: {}, asleep: {})=={code}",
            s.present, s.on_console, s.asleep
        );
    }
    let mut d = MetalDevice::new(Capabilities::default()).unwrap();
    for &(id, side) in INPUTS {
        let surface = SurfaceId(id);
        let layer = CAMetalLayer::new();
        for format in [
            Format::Rgba8Unorm,
            Format::Bgra8Unorm,
            Format::Bgra8UnormSrgb,
            Format::Rgba16Float,
        ] {
            for width in [0, side] {
                let c = MetalSurfaceConfig {
                    width,
                    height: side,
                    format,
                    allows_next_drawable_timeout: true,
                };
                let result = d.attach_metal_layer(surface, layer.clone(), c);
                let code = match result {
                    Ok(()) => 0,
                    Err(e)
                        if e == "invalid drawable extent; fix: supply supported nonzero dimensions" =>
                    {
                        2
                    }
                    Err(e)
                        if e == "unsupported layer format; fix: render into a BGRA8 or RGBA16Float target" =>
                    {
                        3
                    }
                    Err(e) => panic!("{e}"),
                };
                println!(
                    "gm_test_attach(exists: false, hosted: false, w: {width}, h: {side}, format: {}, code: {code})",
                    format as u32
                );
                if code != 0 {
                    continue;
                }
                let duplicate = d.attach_metal_layer(surface, layer.clone(), c).unwrap_err();
                assert_eq!(
                    duplicate,
                    "Metal layer already attached; fix: detach before attaching"
                );
                println!(
                    "gm_test_attach(exists: true, hosted: false, w: {width}, h: {side}, format: {}, code: 1)",
                    format as u32
                );
                d.supply_next_drawable(surface, None).unwrap();
                println!(
                    "gm_surfaces_holds(source: 1, supplied: false)=={}",
                    d.holds_drawable(surface)
                );
                d.release_drawable(surface).unwrap();
                for visible in [false, true] {
                    d.set_surface_visible(surface, visible).unwrap();
                    let fits = d
                        .metal_surface(surface)
                        .unwrap()
                        .fits_pending([width, side]);
                    println!(
                        "gm_surfaces_visible(enabled: {visible}, w: {width}, h: {side})=={fits}"
                    );
                }
                d.detach_surface(surface);
                assert!(d.metal_surface(surface).is_none());
            }
        }
    }
}
