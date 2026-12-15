        let placement:Vec<_>=glyphs.iter().zip(&placed).flat_map(|(g,&(x,a,back))|
            [u64::from(g.glyph.cluster),x.to_bits(),a.to_bits(),u64::from(back)]).collect();
        let mut positions:Vec<_>=placed.iter().map(|p|p.0.to_bits())
            .chain(glyphless.iter().map(|p|p.1.to_bits())).collect();
        let at=k::ct_place(&placement,shown.unwrap_or(0) as u32,hyphen.is_some(),rtl,origin,used,hyphen_advance,&mut positions).unwrap();
        for (g,&x) in glyphs.iter_mut().zip(&positions){
            g.inline=unit(f64::from_bits(x),Rounding::Trunc);
        }
        for (g,&x) in glyphless.iter_mut().zip(&positions[glyphs.len()..]){g.1=f64::from_bits(x);}
