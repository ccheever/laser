        let mut sink=gm_surfaces::GmSnapshotSink {
            latest:slot.as_ref().map_or(u32::MAX,|_|0),
            ..Default::default()
        };
        let mut row=gm_surfaces::GmCapturedFrame {
            generation:slot.as_ref().map_or(0,|f|f.generation),
            ..Default::default()
        };
        gm_surfaces::gm_surfaces_capture(&mut sink,&mut row,width,height,0).unwrap();
        *slot=Some(CapturedFrame{width:row.width,height:row.height,generation:row.generation,bgra8});
    }
