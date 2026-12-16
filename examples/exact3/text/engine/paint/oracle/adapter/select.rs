        let bank_index=paint_index(i-self.start);
        let (byte,source)=self.hyphen_end.map_or((0,0),|end|{
            let at=p.flow.index(end)-1;
            (paint_index(p.flow.cells[at].byte()),paint_index(p.flow.source_start(at)))
        });
        let mut meta=[0u32;3];
        self.phase=if self.ink.0.select(0,bank_index,paint_index(p.flow.cells[i].byte()),
            byte,source,self.hyphen_end.is_some(),&mut meta).unwrap(){
            Phase::EmitGlyphs{bank_index,source:p.flow.source_start(i)..meta[2] as usize,
                baseline,inline,font:FontId(meta[0]).at_size(f32::from_bits(meta[1])),expansion,range_end}
        }else{Phase::Emit};
    }
