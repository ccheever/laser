// Compiled in the private window module of the oracle copy.
#[cfg(test)]
pub(crate) fn collect() {
    use wgpu::{
        PresentMode as P, SurfaceColorSpace as C, SurfaceColorSpaces as CS, TextureFormat as F,
        TextureUsages as U,
    };
    for bgra in [false, true] {
        for rgba in [false, true] {
            let mut offered = vec![F::Rgba16Float, F::Rgb10a2Unorm, F::Bgra8UnormSrgb];
            if rgba {
                offered.push(F::Rgba8Unorm)
            }
            if bgra {
                offered.push(F::Bgra8Unorm)
            }
            for extended in [false, true] {
                for hdr in [false, true] {
                    let spaces = if extended {
                        CS::EXTENDED_SRGB_LINEAR
                    } else {
                        CS::empty()
                    };
                    let color = if hdr {
                        WindowColor::Hdr
                    } else {
                        WindowColor::Sdr
                    };
                    let result = match pick_color(&offered, spaces, color) {
                        Ok((F::Bgra8Unorm, C::Auto)) => 1,
                        Ok((F::Rgba8Unorm, C::Auto)) => 2,
                        Ok((F::Rgba16Float, C::ExtendedSrgbLinear)) => 3,
                        Err(e) if e.contains("no Bgra8Unorm or Rgba8Unorm") => 0,
                        other => panic!("{other:?}"),
                    };
                    println!(
                        "VECTOR wg_color(bgra: {bgra}, rgba: {rgba}, extended: {extended}, hdr: {hdr})=={result}"
                    );
                }
            }
        }
    }
    for modes in [
        &[P::Fifo, P::Immediate, P::Mailbox][..],
        &[P::Immediate, P::Fifo],
        &[P::FifoRelaxed, P::Fifo],
        &[P::Fifo],
    ] {
        println!(
            "VECTOR wg_mode(mailbox: {})=={}",
            modes.contains(&P::Mailbox),
            u32::from(mode(modes) == P::Mailbox)
        );
    }
    let base = Setup {
        format: F::Bgra8Unorm,
        color_space: C::Auto,
        mode: P::Fifo,
        usage: U::RENDER_ATTACHMENT,
        latency: 1,
    };
    for format in [F::Bgra8Unorm, F::Rgba8Unorm, F::Rgba16Float, F::R8Unorm] {
        let fp16 = format == F::Rgba16Float;
        println!(
            "VECTOR wg_readback(bgra: {}, fp16: {fp16})=={}",
            format == F::Bgra8Unorm,
            readback_format(format) as u32
        );
        for extended in [true, false] {
            let color_space = if extended {
                C::ExtendedSrgbLinear
            } else {
                C::Auto
            };
            println!(
                "VECTOR wg_hdr(fp16: {fp16}, extended: {extended})=={}",
                Setup {
                    format,
                    color_space,
                    ..base
                }
                .is_hdr()
            );
        }
    }
    for had in [true, false] {
        for reclaims in [true, false] {
            let mut called = false;
            give_back(had.then_some(42), reclaims, || {
                called = true;
                Ok(())
            })
            .unwrap();
            println!("VECTOR wg_give_back(held: {had}, reclaims: {reclaims})=={called}");
        }
    }
    for current in 1..=3 {
        for latency in [0, 1, 2, 3, 4, u32::MAX] {
            for success in [false, true] {
                let mut setup = Setup {
                    latency: current,
                    ..base
                };
                let mut held = Some(7);
                let mut called = false;
                let status = set_latency(&mut setup, &mut held, latency, |_| {
                    called = true;
                    if success {
                        Ok(())
                    } else {
                        Err("refused".into())
                    }
                });
                let action = if called {
                    assert!(held.is_none());
                    3
                } else if status.is_err() {
                    8
                } else {
                    0
                };
                println!(
                    "VECTOR wg_latency(current: {current}, latency: {latency}, completion: 0)=={action}"
                );
                if called {
                    let result = if status.is_ok() {
                        assert_eq!(setup.latency, latency);
                        4
                    } else {
                        assert_eq!(setup.latency, current);
                        8
                    };
                    println!(
                        "VECTOR wg_latency(current: {current}, latency: {latency}, completion: {})=={result}",
                        if success { 1 } else { 2 }
                    );
                }
            }
        }
    }
    for copy in [false, true] {
        for success in [false, true] {
            let mut setup = base;
            if copy {
                setup.usage |= U::COPY_SRC
            }
            let mut held = Some(7);
            let mut read = None;
            let status = arm_read(&mut setup, &mut held, &mut read, 9, |_| {
                if success {
                    Ok(())
                } else {
                    Err("refused".into())
                }
            });
            let action = if held.is_none() { 3 } else { 4 };
            println!("VECTOR wg_arm(copy: {copy}, completion: 0)=={action}");
            if !copy {
                let result = if status.is_ok() {
                    assert_eq!(read, Some(9));
                    4
                } else {
                    assert_eq!(read, None);
                    8
                };
                println!(
                    "VECTOR wg_arm(copy: {copy}, completion: {})=={result}",
                    if success { 1 } else { 2 }
                );
            }
        }
    }
}

#[cfg(test)]
pub(crate) fn reports() {
    use wgpu::{PresentMode as P, SurfaceColorSpace as C, TextureFormat as F, TextureUsages as U};
    for format in [F::Bgra8Unorm, F::Rgba8Unorm, F::Rgba16Float] {
        for color_space in [C::Auto, C::ExtendedSrgbLinear] {
            for mode in [P::Fifo, P::Mailbox] {
                for latency in [1, 2, 3, u32::MAX] {
                    let text = Setup {
                        format,
                        color_space,
                        mode,
                        latency,
                        usage: U::RENDER_ATTACHMENT,
                    }
                    .describe();
                    println!(
                        "VECTOR wg_check_setup(format: b\"{format:?}\", space: b\"{color_space:?}\", mode: b\"{mode:?}\", latency: {latency}, expected: b{text:?})"
                    );
                }
            }
        }
    }
}
