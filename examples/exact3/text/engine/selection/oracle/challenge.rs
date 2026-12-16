// A stock crate with an extra oracle function. Each comparison observes
// a scalar or a field of the returned record. For a private transition
// with no public Rust status, project its Rust action into the K tag.
pub fn challenge(slot:u32, choose:extern "C" fn(u32,u64,u64)->u64) -> bool {
    use engine_k as k;
    let mut found=false;
    macro_rules! check {
        ($name:ident,$actual:expr,$expected:expr) => {{
            let rust=($expected) as u64;
            let id=NAMES.iter().position(|n|*n==stringify!($name)).unwrap() as u32+1;
            if id==slot {
                assert!(!found);
                found=true;
                k::arm(id,rust,choose);
                te_selection::arm(id,rust,choose);
                te_payload::arm(id,rust,choose);
            }
            let answer=($actual) as u64;
            if id==slot {
                if answer==rust { return false; }
                assert_eq!(answer,rust^1);
            } else {
                assert_eq!(answer,rust,"unchanged {}",stringify!($name));
            }
        }}
    }
    let styles=[TextStyle::default()];
    let mut settings=Settings::default();
    let mut host=DeterministicShaper{em:1.};
    let p=Prepared::new(&Items::plain("ab"),&styles,settings.clone(),&mut host).unwrap();
    let batch=p.layout(&mut host,None);
    let first=&batch[0];
    let n=p.flow.cells.len();
    let plain=p.tabs().is_empty() && p.edge_prefix().is_empty() && p.spaced_hyphens().is_empty()
        && !p.flow.has_place && p.itemization.boxes.is_empty();
    let b=*p.breaks.last().unwrap();
    let used=Measure::new(p.as_ref(),0,0.).through(p.as_ref(),n,false,&mut Budget::new(u32::MAX)).unwrap();
    let a=p.prefix[0];
    let z=p.prefix[n];
    let width=settings.width.to_f64();
    check!(lu_fits,k::lu_fits(used,width).unwrap(),fits(used,width));
    let chosen=[p.breaks.len()];
    let mut job=p.job();
    let pending=job.next(&p,&mut host,None,&mut Budget::new(0));
    let mut j=k::TeLineJob{render:u32::MAX,scan:u32::MAX,..Default::default()};
    check!(te_line_job_next,k::te_line_job_next(&mut j,0,n as u32,0,false,0).unwrap(),pending.is_pending());
    check!(te_settings_default,k::te_settings_default(0).unwrap().tab_size_bits,settings.tab_size.to_bits());
    check!(te_settings_admit,k::te_settings_admit(1,1,false,false,false).unwrap(),settings.admit(&styles,None,None).is_err());
    check!(te_selection_applies,k::te_selection_applies(0,u32::MAX).unwrap(),settings.applies(PlaceRule::TabRange));
    check!(te_selection_height,k::te_selection_height(false,0,1.,2.,3.).unwrap().to_bits(),(1f64+2.+3.).to_bits());
    check!(te_selection_unit,k::te_selection_unit(1.125,3).unwrap().raw,unit(1.125,Rounding::NearestAway).raw());
    check!(te_selection_plain,k::te_selection_plain(false,false,false,false,false).unwrap(),plain);
    check!(te_selection_fit,k::te_selection_fit(0,n as u32,p.trim_end_at(n)as u32).unwrap(),p.trim_end_at(n).max(0).min(n));
    check!(te_selection_advance,k::te_selection_advance(0.,a,z).unwrap().to_bits(),used.to_bits());
    check!(te_selection_total,k::te_selection_total(1.,used).unwrap().to_bits(),(1.+used).to_bits());
    check!(te_offer,k::te_offer(&[0.,0.,a,0.,z,0.,0.,0.,0.,0.],false,false,cfg!(target_arch="aarch64")).unwrap().to_bits(),used.to_bits());
    check!(te_line_direction,k::te_line_direction(0,n as u32,p.base_at(0)as u32,false).unwrap(),p.line_direction(first)==Direction::Rtl);
    check!(te_minimum_width,k::te_minimum_width(first.used.raw(),0,n as u32,0,n as u32,0,false,false,a,a,z).unwrap(),p.minimum_line_width(first).raw());
    check!(te_selection_band,k::te_selection_band(0,settings.width.raw(),settings.width.raw(),0.,false,false,false,false).unwrap().width.to_bits(),width.to_bits());
    check!(te_selection_probe,k::te_selection_probe(1.125,0).unwrap(),unit(1.125,Rounding::Ceil).raw().max(1));
    check!(te_selection_closing,k::te_selection_closing(0,0,false,0.,false,false,0,0,used,z,a,width).unwrap(),closing_edge_overflows_before_atomic(p.as_ref(),0,used,width));
    check!(te_selection_wrap,k::te_selection_wrap(0,n as u32,true,false,false,false,false,false,false,0,0,used,z,a,width).unwrap(),wrap_before_newline(p.as_ref(),0,n,used,width));
    let action=classify_candidate(p.as_ref(),0,n,b,used,width,false,true);
    let bits=match action { CandidateAction::Push{emergency,stop,wrap_newline}=>2+4*emergency as u32+8*stop as u32+16*wrap_newline as u32, _=>unreachable!() };
    check!(te_classify_candidate,k::te_classify_candidate(b.kind as u32,false,true,false,false).unwrap(),bits);
    check!(te_selection_scan,k::te_selection_scan(b.kind as u32,n as u32,0,true).unwrap(),p.allowed(&b));
    check!(te_selection_seek,k::te_selection_seek(p.breaks.len()as u32,0).unwrap().index,p.breaks.partition_point(|b|b.byte()==0));
    let mut seek=k::TeSelectionSeek{high:p.breaks.len()as u32,..Default::default()};
    check!(te_selection_break,k::te_selection_break(&mut seek,0,0,p.breaks[0].byte()as u32).unwrap(),!p.breaks.is_empty());
    check!(te_selection_refit,k::te_selection_refit(batch.len()as u32).unwrap().index,batch.len()-1);
    let mut r=k::TeSelectionRefit{high:batch.len()as u32,cached:u32::MAX,..Default::default()};
    check!(te_selection_cached,k::te_selection_cached(&r).unwrap(),Option::<Line>::None.is_some());
    check!(te_selection_painted,k::te_selection_painted(&mut r,0,used,width).unwrap(),if fits(used,width){4}else{1});
    check!(te_tab_advance,k::te_tab_advance(1.,4.,1.).unwrap().to_bits(),TabStop{interval:4.,minimum:1.}.advance(1.).to_bits());
    let mut m=k::TeMeasure::default();
    check!(te_measure_tab,k::te_measure_tab(&mut m,0,1,false,0.,0.,0.,0.,4.,1.).unwrap(),!Budget::new(0).charge(1));
    check!(te_intrinsic_step,k::te_intrinsic_step(b.kind as u32,true,false,false,true,false,false,false,false,false,false).unwrap(),plain);
    check!(te_intrinsic_used,k::te_intrinsic_used(used,true,true,first.used.raw()).unwrap().raw,first.used.raw());
    check!(te_intrinsic_grow,k::te_intrinsic_grow(0.,0.,used,cfg!(target_arch="aarch64")).unwrap().to_bits(),0f64.max(used).to_bits());
    check!(te_intrinsic_index,k::te_intrinsic_index(0,first.glyphs.len()as u32,1).unwrap(),first.glyphs.len()-1);
    let mut pen=k::TeSelectionPen::default();
    check!(te_intrinsic_glyph,k::te_intrinsic_glyph(&mut pen,1,0,0,1.,true,false,0,0,false).unwrap(),first.glyphs[0].glyph.cluster==0);
    check!(te_shows,k::te_shows(1,2.,1.).unwrap(),Following::HangingItem.shows(2.,1.));
    check!(te_displace,k::te_displace(0,n as u32,false,1.,p.prefix[1],z,width).unwrap(),decoration_displaces(p.as_ref(),0,n,1.,width));
    check!(te_hidden_piece,k::te_hidden_piece(0,u32::MAX,0,0,0).unwrap(),hidden_piece(p.as_ref(),0,0,n));
    let flow=whitespace::phase_one(&Items::plain("a\u{ad}"),&styles);
    let (e,kind)=following(&flow,&styles,&[None,None],1).unwrap();
    check!(te_hyphen_open,k::te_hyphen_open(1).unwrap().end,e);
    let mut h=k::TeSelectionHyphen{cell:1,end:e as u32,level:255,..Default::default()};
    check!(te_hyphen_step,k::te_hyphen_step(&mut h,k::TeFlowSlot{index:e as u32,..Default::default()},true,0,false,false,255).unwrap(),kind as u32);
    let sh=SpacedHyphen{cell:0,end:n,width:1.,glyphs:shaping::empty_run(FontId(0)),following:Following::Hidden};
    check!(te_extension,k::te_extension(&k::TeSpacedHyphen{end:n as u32,following:3,..Default::default()},1.,width,a,z,0,0,0,n as u64).unwrap().present,sh.selection_extension(p.as_ref(),0,1.,width).is_some());
    let mut bal=k::TeSelectionBalance::default();
    check!(te_balanced_lines_next,k::te_balanced_lines_next(&mut bal,0,2,1,0,0).unwrap(),!batch.is_empty());
    check!(te_balanced,k::te_balanced(&[chosen[0]as u64],1,p.breaks.len()as u64).unwrap(),chosen.len()==batch.len() && chosen.last()==Some(&p.breaks.len()));
    bal.phase=3;
    check!(te_selection_pair,k::te_selection_pair(&mut bal,0,1,0,0,false).unwrap(),used.is_finite());
    check!(te_selection_indent,k::te_selection_indent(0,settings.indent.raw()).unwrap().to_bits(),settings.indent.to_f64().to_bits());
    let mut store=te_selection::host::Session::new(1).unwrap();
    store.create(0).unwrap();
    let indices=[1usize];
    check!(te_selection_any,store.any(0).unwrap(),Vec::<usize>::new().first().is_some());
    check!(te_selection_push,store.push(0,0,true).unwrap(),!batch.is_empty());
    assert!(store.push(0,1,false).unwrap());
    check!(te_selection_seal,store.seal(0).unwrap(),indices.len());
    check!(te_selection_choice,store.choice(0,0).unwrap(),indices[0]);
    check!(te_selection_earlier,store.earlier(0).unwrap(),[0usize].partition_point(|i|*i<indices[0]));
    check!(te_selection_switch_queue,store.switch_queue(0).unwrap(),0<indices[0]);
    let intervals=[(LayoutUnit::ZERO,LayoutUnit::from_raw(1))];
    check!(te_selection_interval,store.interval(0,0,1).unwrap(),intervals.len());
    check!(te_selection_ask,store.ask(0,64).unwrap(),intervals[0].1.raw()<64);
    check!(te_selection_position,store.position(0).unwrap(),intervals.iter().position(|p|p.0==LayoutUnit::ZERO).unwrap());
    check!(te_selection_reply,store.reply(0,true).unwrap(),fits(0.,1.));
    check!(te_selection_line,store.line(0,first.bytes.end as u32).unwrap(),!batch.is_empty());
    check!(te_selection_candidate,store.candidate(0,b.byte()as u32,b.kind as u32,true).unwrap(),p.allowed(&b));
    check!(te_selection_count,store.count(0).unwrap(),batch.len());
    check!(te_selection_endpoint,store.endpoint(0,0).unwrap(),[b].binary_search_by_key(&first.bytes.end,|b|b.byte()).unwrap()+1);
    check!(te_selection_prefix,store.prefix(0,1).unwrap(),b.kind==BreakKind::Forced);
    check!(te_selection_read,store.read(0,1,&mut [0;3]).unwrap(),!batch.is_empty());
    check!(te_selection_measure,store.measure(0,0,1,false).unwrap(),used.is_finite());
    assert_eq!(store.measure(0,0,1,true).unwrap(),1);
    check!(te_selection_select,store.select(0,1).unwrap(),batch.len()==1);
    check!(te_selection_valid,store.valid(0).unwrap(),first.bytes.end==b.byte());
    check!(te_selection_output,store.output(0,0).unwrap(),batch.len());
    let mut lines=te_payload::host::Session::new(1).unwrap();
    lines.create(0).unwrap();
    check!(te_payload_level,lines.level(0,p.bidi.base as u32,0,0,255,true).unwrap(),p.bidi.level(0).unwrap());
    check!(te_payload_cell,lines.cell(0,0,1,97,0,1,0,false).unwrap(),p.flow.cells[0].is_text());
    check!(te_payload_cache_run,lines.cache_run(0,0,1,0).unwrap(),!p.runs.is_empty());
    check!(te_payload_locate,lines.locate(0,1,&mut [0]).unwrap(),p.flow.index(1));
    check!(te_payload_segment,lines.segment(0,0,1,0,1,&mut [0;5]).unwrap(),1+usize::from(p.trim_end_at(1)>0));
    check!(te_payload_clip,lines.clip(0,0,0,1,1,&mut [0;5]).unwrap(),p.runs[0].run.bytes.contains(&0));
    let soft=Prepared::new(&Items::plain("a\u{ad} b"),&styles,Settings::default(),&mut host).unwrap();
    let rows=soft.spaced_hyphens();
    let h=&rows[0];
    check!(te_payload_add_hyphen,lines.add_hyphen(0,h.cell as u32,h.end as u32,h.width.to_bits(),h.following as u32).unwrap(),!rows.is_empty());
    check!(te_payload_find_hyphen,lines.find_hyphen(0,0,3,soft.flow.cells.len() as u32,&mut [0;5]).unwrap(),soft.spaced_hyphen(0,3).is_some());
    check!(te_payload_put,lines.put(0,0,&[0;14]).unwrap(),!first.glyphs.is_empty());
    check!(te_payload_seal_line,lines.seal_line(0,&[0;24]).unwrap(),!batch.is_empty());
    check!(te_payload_take_line,lines.take_line(0,&mut [0;25]).unwrap(),batch.first().is_some());
    check!(te_payload_take_place,lines.take_place(0,&mut [0;14]).unwrap(),first.glyphs[0].glyph.cluster);
    found || slot==0
}
