"""Convert the producer's rows into an unpublished K preparation job."""
import re

def stage(engine):
    items=engine/'items.rs'
    items.write_text(items.read_text()+'''
impl Cell {
    pub(crate) fn prepare_word(self) -> u32 { self.ch_and_tag }
}
''')
    path=engine/'lines/prepare.rs'
    s=path.read_text()
    s=s.replace('let mut projection =', '''let mut index_store=prep_index::host::Session::new(1).unwrap();
        index_store.create(0).unwrap();
        let mut projection =''')
    # All three requests (text, tab, soft hyphen) may suspend.
    s,n=re.subn(r'shaping::isolated_steps\(.*?\)\s*\.await',lambda m:'''{
                        assert!(index_store.issue(0,ticket).unwrap());
                        let reply='''+m[0]+''';
                        assert!(index_store.settle(0,ticket,ticket,false).unwrap());
                        ticket=ticket.checked_add(1).unwrap();
                        reply
                    }''',s,flags=re.S)
    assert n==3,n
    s=s.replace('index_store.create(0).unwrap();','index_store.create(0).unwrap(); let mut ticket=0u32;')
    s=s.replace('''let width = flow.atomic(span.start).unwrap().width;
                    advances[span.start] = width.to_f64();''','''let a=flow.atomic(span.start).unwrap();
                    let src=flow.source(span.start);
                    let bits=index_store.atomic(0,first_cell.byte().try_into().unwrap(),
                        flow.byte(span.end).try_into().unwrap(),flow.style(span.start).try_into().unwrap(),
                        a.node.index,a.node.generation,src.start.try_into().unwrap(),src.end.try_into().unwrap(),
                        a.width.raw(),a.height.raw(),a.baseline.raw(),a.out_of_flow).unwrap();
                    assert_ne!(bits,u64::MAX);
                    advances[span.start]=f64::from_bits(bits);''')
    s=s.replace('runs.push(cached);','''use shaping::SafeBits;
            let (tag,bits,heap):(u32,u64,&[u64])=match &cached.safe {
                SafeBits::AllUnsafe=>(0,0,&[]),SafeBits::AllSafe=>(1,0,&[]),
                SafeBits::Inline(w)=>(2,*w,&[]),SafeBits::Heap(ws)=>(3,0,ws),
            };
            assert!(index_store.cache(0,cached.run.bytes.start.try_into().unwrap(),
                cached.run.bytes.end.try_into().unwrap(),cached.run.level.0 as u32,
                resolved_default_base as u32,tag,shaping::joining_run(&cached.run),bits,heap).unwrap());
            if let Some(keys)=&cached.clusters {
                for block in keys.chunks(256) { assert!(index_store.keys(0,block).unwrap()); }
            } else {
                for block in cached.glyphs.chunks(256) {
                    let mut keys=[0u32;256];
                    for (k,g) in keys.iter_mut().zip(block) { *k=g.cluster; }
                    assert!(index_store.keys(0,&keys[..block.len()]).unwrap());
                }
            }
            runs.push(cached);''')
    s=s.replace('let width = glyphs.glyphs.iter().map(|g| f64::from(g.advance)).sum();','''for block in glyphs.glyphs.chunks(256) {
                        let mut values=[0.;256];
                        for (v,g) in values.iter_mut().zip(block) { *v=f64::from(g.advance); }
                        index_store.hyphen(0,i as u32,end as u32,following as u32,&values[..block.len()],false).unwrap();
                    }
                    let width_bits=index_store.hyphen(0,i as u32,end as u32,following as u32,&[],true).unwrap();
                    assert_ne!(width_bits,u64::MAX);
                    let width=f64::from_bits(width_bits);''')
    s=s.replace('batch[used] = engine_k::TePrepareMeasure', '''assert!(index_store.cell(0,c.byte().try_into().unwrap(),c.prepare_word(),
                merged.original.get(i).map_or(0,|v|*v as u32),merged.classes.get(i).map_or(0,|v|*v as u32),
                merged.level(i).unwrap_or(255) as u32).unwrap());
            batch[used] = engine_k::TePrepareMeasure''')
    i=s.index('let runs_contiguous_same_level =')
    s=s[:i]+'''let proof=index_store.header(0,flow.text.len() as u64).unwrap();
        let runs_contiguous_same_level=proof&1!=0;
        '''+s[s.index('let style = &owned_styles[0];',i):]
    s=s.replace('(0..cells).all(|i| merged.level(i) == Some(1))','proof&2!=0')
    i=s.index('let safe_at_byte =')
    s=s[:i]+'''let check_break_safe = |index_store: &mut prep_index::host::Session,byte:usize| {
            let end=flow.index(byte);
            let w=owned_styles[0].white_space;
            let bounds=index_store.trim(0,end as u32,if trim_end.is_empty() {whitespace::phase_two(w) as u32} else {2},
                trim_start.is_empty() && whitespace::collapses(w)).unwrap();
            assert_ne!(bounds,u64::MAX);
            let te=trim_end.get(end).copied().unwrap_or(bounds as u32);
            let ts=trim_start.get(end).copied().unwrap_or((bounds>>32) as u32);
            index_store.safe(0,flow.byte(te as usize)as u64).unwrap() &&
                index_store.safe(0,flow.byte(ts as usize)as u64).unwrap()
        };
        '''+s[s.index('let mut exact =',i):]
    for arg in ('0','b.byte'):
        s=s.replace(f'check_break_safe({arg}, &trim_end, &trim_start)',f'check_break_safe(&mut index_store,{arg})')
    s=s.replace('breaks.push(BreakPoint::new(b.byte, b.kind));','''let compact=index_store.point(0,b.byte as u64,b.kind as u32,breaks.len().try_into().unwrap()).unwrap();
            let kind=match compact>>32 {
                0=>BreakKind::Soft,1=>BreakKind::Forced,2=>BreakKind::Emergency,3=>BreakKind::End,
                _=>panic!("invalid break row")
            };
            breaks.push(BreakPoint::new(compact as u32 as usize,kind));''')
    path.write_text(s)
