        let space = self.cell + 1;
        let out = engine_k::te_extension(self.following as u32, before, available,
            p.prefix.get(space).copied().unwrap_or_default(),
            p.prefix.get(space+1).copied().unwrap_or_default(),
            self.width, p.base_at(self.cell) as u32,
            p.bidi.level(space).unwrap_or(255) as u32,
            p.flow.source_start(first) as u64, p.flow.source_end(self.end-1) as u64).unwrap();
        (out.present != 0).then(|| (
            LineSelectionExtension {
                source: out.first as usize..out.last as usize,
                advance: LayoutUnit::from_raw(out.advance),
            },
            LayoutUnit::from_raw(out.gap),
        ))
