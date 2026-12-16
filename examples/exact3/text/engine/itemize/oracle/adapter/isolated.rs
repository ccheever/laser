fn shape_store()->itemize_owner::shape_store::host::Session {
    let mut store=itemize_owner::shape_store::host::Session::new(1).unwrap();
    store.create(0).unwrap();
    store
}

pub(crate) struct IsolatedShape {
    job: engine_k::TeItemizeShape,
    wait: itemize_owner::shape_store::host::Session,
    bytes: Vec<u8>,
    sources: Vec<u32>,
    buffer: Option<ShapeParagraph>,
    reply: Option<ShapedRun>,
    projected: Option<itemize_owner::host::Session>,
}

impl Drop for IsolatedShape {
    fn drop(&mut self) {
        let _=self.wait.cancel_wait(0);
        let _=engine_k::te_itemize_cancel_shape(&mut self.job);
    }
}

impl IsolatedShape {
    fn new(run:&Run,style:&TextStyle,target:Range<usize>,selected:Range<usize>,edges:Edges)->Self {
        let flags=edges.join_start as u32 | ((edges.join_end as u32)<<1) | ((edges.hyphen as u32)<<2);
        let wire=|v:usize| u32::try_from(v).unwrap_or(u32::MAX);
        let job=engine_k::te_itemize_shape_new(wire(target.start),wire(target.end),
            wire(selected.start),wire(selected.end),flags,run.font.0,run.font.size().to_bits(),
            run.level.0.into(),run.script as u32,style.lang.0,style.font.features.0,0).unwrap();
        Self{job,wait:shape_store(),bytes:vec![],sources:vec![],buffer:None,reply:None,projected:None}
    }

    fn advance(&mut self,text:&str,shared:Option<&ShapeParagraph>,
        request_run:impl FnOnce(&ShapeRequest<'_>)->Poll<ShapedRun>)->Poll<Result<ShapedRun,ShapeFailure>> {
        let j=&mut self.job;
        if j.stage==2 && self.bytes.is_empty() {
            let capacity=(j.end-j.start).saturating_add(7) as usize;
            self.bytes.resize(capacity,0);
            self.sources.resize(capacity,0);
        }
        let glyph=self.reply.as_ref().and_then(|r|r.glyphs.get(j.cursor as usize));
        let status=engine_k::te_isolated_steps(text.as_bytes(),&wire_glyph(glyph),j,&mut self.bytes,&mut self.sources).unwrap();
        match status.tag {
            0=>{
                let mut reply=self.reply.take().unwrap();
                if status.detail==1 {
                    reply.glyphs=if let Some(mut rows)=self.projected.take() {
                        assert!(rows.publish(0,status.written).unwrap());
                        (0..status.written).map(|i|{
                            let mut w=[0;5];
                            assert!(rows.glyph(0,i,&mut w).unwrap());
                            Glyph{id:w[0],advance:f32::from_bits(w[1]),x_offset:f32::from_bits(w[2]),y_offset:f32::from_bits(w[3]),cluster:w[4]}
                        }).collect()
                    } else {Box::default()};
                    reply.unsafe_to_break=None;
                    reply.unsafe_to_concat=None;
                }
                assert_eq!(reply.glyphs.len(),status.written as usize);
                Poll::Ready(Ok(reply))
            }
            1=>{
                if j.source!=u32::MAX {
                    let rows=self.projected.get_or_insert_with(||{
                        let mut rows=itemize_owner::host::Session::new(1).unwrap();
                        rows.create(0).unwrap();
                        rows
                    });
                    let g=wire_glyph(glyph);
                    assert!(rows.append(0,g.id,g.advance,g.x,g.y,j.source,j.received).unwrap());
                }
                Poll::Pending
            }
            2=>{
                assert!(self.wait.issue(0,status.detail,j.buffered,j.start,j.end,j.first,j.last).unwrap());
                if j.buffered!=0 && self.buffer.is_none() {
                    self.buffer=Some(core::str::from_utf8(&self.bytes[..j.written as usize]).unwrap().into());
                }
                let target=j.target as usize..j.limit as usize;
                let request=ShapeRequest{
                    paragraph:self.buffer.as_ref().map_or(text,|b|b.as_str()),
                    shared:self.buffer.as_ref().or(shared),context:target.clone(),target,
                    font:FontId(j.font).at_size(f32::from_bits(j.size)),features:FeatureSetId(j.features),
                    level:BidiLevel(j.level as u8),script:Script(j.script),lang:Lang(j.lang),
                };
                if let Poll::Ready(reply)=request_run(&request) {
                    let count=self.wait.deliver(0,status.detail,reply.glyphs.len().try_into().unwrap()).unwrap();
                    assert_ne!(count,u32::MAX);
                    let generation=j.generation;
                    assert!(engine_k::te_itemize_deliver(j,generation,status.detail,reply.font.0,
                        reply.font.size().to_bits(),count).unwrap());
                    self.reply=Some(reply);
                }
                Poll::Pending
            }
            _=>Poll::Ready(Err(ShapeFailure::InvalidReply))
        }
    }
