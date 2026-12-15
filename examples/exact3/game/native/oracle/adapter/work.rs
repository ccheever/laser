        let mut totals=[0;7];
        let pair=|a:&Span,b:&Span|(a.start,a.end,b.start,b.end);
        for command in commands{
            let (kind,(a,b,c,d))=match command{
                GpuCommand::BeginRenderPass(_)=>(1,(0,0,0,0)),
                GpuCommand::Draw(vertices,instances)=>(2,pair(vertices,instances)),
                GpuCommand::DrawIndexed(indices,_,instances)=>(3,pair(indices,instances)),
                GpuCommand::DrawIndirect(..)|GpuCommand::DrawIndexedIndirect(..)=>(4,(0,0,0,0)),
                _=>continue
            };
            assert!(gn::gn_work(kind,a,b,c,d,&mut totals).unwrap());
        }
        let wide=|i:usize|u128::from(totals[i])|(u128::from(totals[i+1])<<64);
        Self{render_passes:totals[0]as usize,draws:totals[1]as usize,direct_indices:wide(2),
            direct_vertices:wide(4),indirect_draws:totals[6]as usize}
