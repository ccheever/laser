        let mut plan = [0; 8];
        assert!(k::rc_layer_plan(&write, array.format as u32, room, whole, &mut plan).unwrap());
        let [rows, pitch, length, top, high, remaining, next, _] = plan;
        if rows == 0 {
            if room == gpu.bound {
                crate::refusal::layer_write(array.name, write.layer, x, y, width, height, 0);
            }
            break;
        }
        let (size, mip_offset) = if MIPS { array.mip(write.mip) } else { (array.size, 0) };
        let pixels = slot.producer.layer(array.binding, write.layer);
        let offset = u32::try_from(w.bytes.len()).expect("a frame's bytes fit 4 GiB");
        let mut writer = k::RcWriter {
            commands: 0,
            count: w.commands.len().try_into().unwrap(),
            bytes: 0,
            length: offset,
            written: w.written,
        };
        assert!(k::rc_assets_reserve(&mut writer, length).unwrap());
        w.bytes.resize(writer.length as usize, 0);
        assert!(k::rc_layers_write(&write, array.format as u32, size[0], mip_offset as u64,
                                   rows, true, first, pixels, &mut w.bytes[offset as usize..]).unwrap());
        let region = Rect { x, y: top, width, height: high };
