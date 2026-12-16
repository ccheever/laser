    let whole = gpu.fault(RenderFault::LayerWriteWhole);
    let first = gpu.fault(RenderFault::LayerRowFirst);
    let mut job = k::RcAssetsUpload {
        room: gpu.bound,
        writer: k::RcWriter {
            count: w.commands.len().try_into().unwrap(),
            length: w.bytes.len().try_into().expect("a frame's bytes fit 4 GiB"),
            written: w.written,
            ..Default::default()
        },
        ..Default::default()
    };
    while let Some(&write) = gpu.writes.get(job.done as usize) {
        let slot = &mut slots[write.slot as usize];
        let array = &slot.registered.arrays[write.array as usize];
        let LayerWrite{x,y,width,height,..}=write;
        match k::rc_assets_begin(&mut job, &write, array.format as u32, gpu.bound, whole, MIPS).unwrap() {
            0 => break,
            1 => (),
            2 => crate::refusal::layer_write(array.name, write.layer, x, y, width, height, 0),
            _ => panic!("invalid layer reservation"),
        }
        let (size, base) = array.mip(write.mip);
        let pixels = slot.producer.layer(array.binding, write.layer);
        w.bytes.resize(job.writer.length as usize, 0);
        transfer(&write, array.format, size[0], base, job.rows, true, first,
                 pixels, &mut w.bytes[job.offset as usize..]);
        let region = Rect { x, y: job.top, width, height: job.height };
        let bytes = ByteRange { offset: job.offset, length: job.length };
        let texture = gpu.array(&write, &slot.registered);
        w.push(match job.kind {
            1 => Command::WriteTexture(texture, region, bytes, job.pitch, write.layer),
            2 => Command::WriteTextureMip(texture, region, bytes, job.pitch, write.layer, write.mip),
            _ => unreachable!(),
        });
        assert!(k::rc_assets_publish(&mut job, &mut gpu.writes, write.row).unwrap());
        w.written = job.writer.written;
        #[cfg(debug_assertions)]
        { gpu.layer_bytes += job.length as u64; }
    }
    let still = gpu.fault(RenderFault::LayerEpochStill);
    let finish = k::rc_assets_close(&job, &mut gpu.writes, renderer.epoch, still).unwrap();
    assert!(finish.count as usize <= gpu.writes.len());
    gpu.writes.truncate(finish.count as usize);
