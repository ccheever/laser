use exact_gpu_device::*;
fn main() {
    let t = ResourceTable::new(1, Capabilities(0));
    let tex = Handle::new(6, 1);
    let view = Handle::new(7, 1);
    let desc = TextureDesc {
        size: Size {
            width: 7,
            height: 5,
        },
        format: Format::Bgra8Unorm,
        usage: TextureUsage::RENDER_ATTACHMENT,
        samples: SampleCount::One,
        layers: 0,
    };
    let frame = Frame {
        commands: vec![
            Command::CreateTexture(tex, desc.clone()),
            Command::CreateTextureView(view, tex),
            Command::CreateBuffer(
                Handle::new(42, 1),
                BufferDesc {
                    size: 16,
                    usage: BufferUsage::COPY_DST,
                },
            ),
        ],
        bytes: vec![],
    };
    for fail in [false, true] {
        let mut count = 0;
        let mut check = |_: &Command, v: ValidationView<'_, '_>| {
            count += 1;
            let a = v.texture(&tex)?;
            assert_eq!(a, &desc);
            if count == 2 {
                assert_eq!(v.attachment(&view)?, a);
                assert_eq!(v.attachment_size(&view)?, desc.size);
                assert_eq!(v.view_mip(&view)?, (tex, 0, 1));
                if fail {
                    return Err("unknown Buffer handle 42; λ".to_string());
                }
            }
            Ok(())
        };
        let r = validate_native(&frame, &t, &mut check);
        println!("{r:?} {count}");
        if fail {
            assert_eq!(count, 2);
            let e = r.unwrap_err();
            assert_eq!(e.command_index, 1);
            assert_eq!(e.reason, "use before creation: unknown Buffer handle 42; λ");
        } else {
            assert_eq!(count, 3);
            count = 0;
            assert_eq!(
                r,
                validate_native_whole(&frame, &t, |_, v| {
                    count += 1;
                    v.texture(&tex)?;
                    if count == 2 {
                        v.attachment(&view)?;
                        v.attachment_size(&view)?;
                        v.view_mip(&view)?;
                    }
                    Ok(())
                })
            );
        }
    }
}
