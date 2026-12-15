        let data:Vec<_>=glyphs.iter().flat_map(|g|[g.inline.raw() as u32,
            unit(f64::from(g.glyph.advance),Rounding::NearestAway).raw() as u32]).collect();
        let ranges:Vec<_>=text_ranges.iter().flat_map(|(byte,r)|
            [r.position.x.raw() as u32,r.width.raw() as u32,*byte as u32]).collect();
        let mut order=vec![0;ranges.len()];
        assert!(k::ct_intervals(&data,&ranges,unit(origin,Rounding::Trunc).raw(),&mut order).unwrap());
        let intervals=order.chunks_exact(3).map(|r|{
            let (byte,range)=&text_ranges[r[0] as usize];
            PlacedTextRange{byte:*byte,glyphs_before:r[1] as usize,gap:LayoutUnit::from_raw(r[2] as i32),
               advance:range.width,range:range.clone()}
        }).collect();
