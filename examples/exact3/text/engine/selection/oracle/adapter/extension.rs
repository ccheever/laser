        let space = self.cell + 1;
        let row=engine_k::TeSpacedHyphen {
            cell:self.cell.try_into().unwrap(), end:self.end.try_into().unwrap(),
            width_bits:self.width.to_bits(), glyphs:0, following:self.following as u32,
        };
        let out = engine_k::te_extension(&row, before, available,
            p.prefix.get(space).copied().unwrap_or_default(),
            p.prefix.get(space+1).copied().unwrap_or_default(),
            p.base_at(self.cell) as u32,
            selection_level(p,space),
            p.flow.source_start(first) as u64, p.flow.source_end(self.end-1) as u64).unwrap();
        if out.present==2 { panic!("defined layout length: NanInput"); }
        (out.present != 0).then(|| (
            LineSelectionExtension {
                source: out.first as usize..out.last as usize,
                advance: LayoutUnit::from_raw(out.advance),
            },
            LayoutUnit::from_raw(out.gap),
        ))
