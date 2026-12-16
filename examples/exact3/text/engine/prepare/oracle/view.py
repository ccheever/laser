"""Stage bounded snapshots for queries on a publicly mutable Rust core."""
def stage(engine):
    p=engine/'lines/prepared.rs'
    s=p.read_text()
    i=s.index('let mut search',s.index('fn spaced_hyphen('))
    # Preserve the allocation-free portable singleton and empty path.
    s=s[:i]+'''if hyphens.len()>1 {
            let mut view_store=prep_view::host::Session::new(1).unwrap();
            view_store.create(0).unwrap();
            for h in hyphens {
                assert!(view_store.add(0,h.cell.try_into().unwrap(),h.end.try_into().unwrap(),
                    h.following as u32,h.width).unwrap());
            }
            let id=view_store.find(0,start.try_into().ok()?,end.try_into().ok()?,
                self.flow.cells.len().try_into().unwrap()).unwrap();
            return hyphens.get(id as usize);
        }
        '''+s[i:]
    i=s.index('let Some(next)',s.index('fn after_hanging_space_with'))
    j=s.index('self.itemization.context(prev)',i)
    s=s[:i]+'''let mut view_store=prep_view::host::Session::new(1).unwrap();
        view_store.create(0).unwrap();
        let word=self.trim_end_at(end);
        let prior=word.saturating_sub(1);
        for i in [prior,prev] {
            assert!(view_store.level(0,self.bidi.original.get(i).map_or(0,|v|*v as u32),
                self.bidi.classes.get(i).map_or(0,|v|*v as u32),
                self.bidi.levels.get(i).copied().unwrap_or(Some(self.bidi.base)).unwrap_or(255) as u32).unwrap());
        }
        let origin=cells[prev].byte();
        let mut scan=|i:usize|{
            let src=self.flow.source(i);
            let value=view_store.scan(0,(cells[i].byte()-origin)as u32,(self.flow.byte(i+1)-origin)as u32,
                src.start.try_into().unwrap(),src.end.try_into().unwrap(),self.flow.style(i).try_into().unwrap(),
                cells[i].prepare_word()).unwrap();
            assert_ne!(value,u64::MAX);
            value
        };
        let before=scan(prev);
        let mut cursor=end;
        let first=scan(cursor);
        let mut next=first;
        while next&(1<<24)!=0 {
            cursor+=1;
            if cursor==cells.len(){return false;}
            next=scan(cursor);
        }
        engine_k::te_prepare_hang(
            first&(1<<24)!=0,before as u32&0x1fffff,
            whitespace::phase_two(self.styles[(before>>32)as usize].white_space)as u32,
            next as u32&0x1fffff,next&(1<<25)!=0,word>0 && word<end,
            view_store.changed(0,self.bidi.base as u32).unwrap(),
            '''+s[j:]
    i=s.index('engine_k::te_prepare_allowed(',s.index('fn allowed_with'))
    s=s[:i]+'''let cluster=if let Some(r)=run.filter(|r|shaping::joining_run(&r.run)) {
            let mut view_store=prep_view::host::Session::new(1).unwrap();
            view_store.create(0).unwrap();
            let count=r.clusters.as_ref().map_or(r.glyphs.len(),|v|v.len());
            assert!(view_store.run(0,r.run.bytes.start as u32,r.run.bytes.end as u32,
                b.byte,b.kind as u32,count.try_into().unwrap()).unwrap());
            let mut key=0;
            loop {
                let request=view_store.cluster(0,key).unwrap();
                assert_ne!(request,u64::MAX);
                if request>>32!=0 {break request as u32;}
                let i=request as usize;
                key=match &r.clusters {Some(cs)=>cs[i],None=>r.glyphs[i].cluster};
            }
        } else { 0 };
        '''+s[i:]
    s=s.replace('run.map_or(0, |r| r.cluster_start(byte) as u32)','cluster')
    p.write_text(s)
