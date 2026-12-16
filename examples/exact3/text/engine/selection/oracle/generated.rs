// Compiled into separate copies of the engine. Communicate complete answers
// over an anonymous pipe so the comparison needs only one paragraph in memory.
#[test]
fn selection_generated() {
    use std::io::{Read,Write,BufReader,BufWriter};
    use std::fs::OpenOptions;
    let count:usize=std::env::var("TE_COUNT").unwrap().parse().unwrap();
    let fd=std::env::var("TE_PIPE").unwrap();
    let reference=std::env::var("TE_ARM").unwrap()=="stock";
    let file=OpenOptions::new().read(!reference).write(reference).open(format!("/dev/fd/{fd}")).unwrap();
    let (mut source,mut sink)=if reference { (None,Some(BufWriter::new(file))) }
        else { (Some(BufReader::new(file)),None) };
    let mut seed=0x49cebfde714c081bu64;
    let mut draw=||{
        seed^=seed<<13;
        seed^=seed>>7;
        seed^=seed<<17;
        seed as usize
    };
    struct Search { ends:Vec<usize>, i:usize }
    impl BalanceSearch for Search {
        fn poll(&mut self,b:&mut Budget,measure:&mut dyn FnMut(usize,usize,&mut Budget)->Poll<f64>)->Poll<Vec<usize>> {
            while self.i<self.ends.len() {
                let left=self.i.checked_sub(1).map_or(0,|i|self.ends[i]);
                let Poll::Ready(_)=measure(left,self.ends[self.i],b) else {return Poll::Pending};
                self.i+=1;
            }
            Poll::Ready(core::mem::take(&mut self.ends))
        }
    }
    let tokens=["a","e\u{301}"," ","\n","\t","\u{ad}","字","א","ل","\u{200b}","🎵","\r\n",
        "\u{2066}x\u{2069}","\u{200d}","-","\0","1","\u{a0}","\u{2028}","\u{2067}א\u{2069}"];
    let mut answer=Vec::<u8>::new();
    let mut stock=Vec::<u8>::new();
    let mut total=0;
    let mut polls=0;
    let mut lines=0;
    for case in 0..count {
        let bits=draw();
        let n=if case==0 {0} else if case==1 {256} else {1+draw()%8};
        let mut text=String::new();
        for _ in 0..n { text.push_str(tokens[draw()%tokens.len()]); }
        let white_space=[WhiteSpace::Normal, WhiteSpace::PreWrap, WhiteSpace::Pre,
            WhiteSpace::BreakSpaces,WhiteSpace::PreLine][draw()%5];
        let mut shaper=DeterministicShaper {em: [1.,0.5,1.03125,3.75][draw()%4]};
        let style=TextStyle { white_space, letter_spacing:LayoutUnit::from_raw((bits%4) as i32),
            overflow_wrap:if bits&8!=0 {OverflowWrap::Anywhere}else{OverflowWrap::Normal},
            ..Default::default() };
        let settings=Settings { width: LayoutUnit::from_raw((draw()%512) as i32),
            indent: LayoutUnit::from_raw((draw()%97) as i32-48),
            direction:if bits&4!=0 {Direction::Rtl}else{Direction::Ltr},..Default::default()};
        answer.clear();
        macro_rules! add { ($($expr:expr),+ $(,)?)=>{{ $(answer.extend_from_slice(&($expr as u64).to_le_bytes());)+ }} }
        let items=Items::plain(&text);
        let flow=whitespace::phase_one(&Items::plain(&format!("a\u{ad}{}{text}", " ".repeat(bits%4))), &[style.clone()]);
        let levels=vec![Some((bits&1)as u8);flow.cells.len()];
        let (end,tag)=following(&flow,&[style.clone()],&levels,1).map_or((0,4),|(e,k)|(e,k as u32));
        add!(end,tag);
        // Every paragraph also exercises a real discretionary, even when
        // the unconstrained stream is empty or has no hyphen opportunities.
        let annotated=Items::plain(&format!("a\u{ad} {}z",text));
        let q=Prepared::new(&annotated,&[style.clone()],settings.clone(),&mut shaper).unwrap();
        let limit=q.flow.cells.len();
        let first=(bits>>6)%2;
        let stop=3+(bits>>7)%(limit-2);
        let before=q.prefix[1];
        let available=settings.width.to_f64();
        let h=SpacedHyphen{cell:1,end:3,width:((bits>>8)%512)as f64/64.,
            glyphs:shaping::empty_run(FontId(0)),
            following:[Following::WithinText, Following::HangingItem,
                Following::TrailingItem, Following::Hidden][(bits>>3)%4]};
        add!(hidden_piece(q.as_ref(),1,first,stop),
             decoration_displaces(q.as_ref(),1,stop,before,available),
             h.shows(before,available));
        if let Some((ext,gap))=h.selection_extension(q.as_ref(),first,before,available) {
            add!(1,ext.source.start,ext.source.end,ext.advance.raw(),gap.raw());
        } else {add!(0);}
        let mut meter=Measure::new(q.as_ref(),first,0.);
        for idx in [3,stop,limit] {
            let mut budget=Budget::new(u32::MAX);
            let width=meter.through(q.as_ref(),idx,true,&mut budget);
            add!(width.is_some(),width.unwrap_or_default().to_bits(),budget.spent);
        }
        match Prepared::new(&items,&[style],settings,&mut shaper) {
          Err(e)=>{add!(0);answer.extend(format!("{e:?}").as_bytes());}
          Ok(p)=>{
            add!(1,p.min_content_width(&mut shaper).raw(),p.max_content_width(&mut shaper).raw());
            let batch=p.layout(&mut shaper,None);
            let policy=BalancePolicy { max_lines:bits%6, select:|_,ends,_,_|Box::new(Search{ends:ends.to_vec(),i:0}) };
            let mut job=BalancedLines::default();
            let mut turn=0;
            loop {
                let mut budget=Budget::new(if turn==0 {0}else{1+(bits%8)as u32});
                turn+=1;
                assert!(turn<100000,"stalled {case} {text:?}");
                let reply=job.next(&p,&mut shaper,policy,&mut budget);
                polls+=1;
                add!(budget.spent,budget.remaining);
                match reply {
                    Poll::Pending=>add!(0),
                    Poll::Ready(None)=>{ add!(1);break; },
                    Poll::Ready(Some(l))=>add!(2,l.bytes.start,l.bytes.end,l.block.raw(),l.height.raw(),l.used.raw(),l.glyphs.len()),
                }
            }
            add!(batch.len());
            for l in batch {
                lines+=1;
                add!(p.line_direction(&l),p.minimum_line_width(&l).raw(),l.bytes.start,l.bytes.end,
                    l.source.start,l.source.end,l.block.raw(),l.origin.raw(),l.height.raw(),l.baseline.raw(),
                    l.used.raw(),l.available.raw(),l.scrollable_width.raw(),l.forced,l.empty_inline_line,
                    l.shifted_baselines,l.discretionary.unwrap_or(usize::MAX),l.shape_failure.map_or(3,|f|f as u32));
                if let Some((ref e,g))=l.selection_extension {add!(1,e.source.start,e.source.end,e.advance.raw(),g.raw());}
                else {add!(0);}
                if let Some([a,b])=l.hanging {add!(1,a.raw(),b.raw());}else{add!(0);}
                add!(l.glyphs.len(),l.atomics.len(),l.pieces.len(),l.text_ranges.len());
                for g in l.glyphs {
                    add!(g.glyph.id,g.glyph.advance.to_bits(),g.glyph.x_offset.to_bits(),g.glyph.y_offset.to_bits(),
                         g.glyph.cluster,g.source.start,g.source.end,g.font.0,g.font.size().to_bits(),g.inline.raw(),g.baseline.raw());
                }
                for r in l.text_ranges {
                    add!(r.byte,r.range.character,r.range.source.start,r.range.source.end,r.range.position.x.raw(),
                         r.range.position.y.raw(),r.range.width.raw(),r.glyphs_before,r.gap.raw(),r.advance.raw());
                }
                for a in l.atomics { add!(a.node.index,a.node.generation,a.source.start,a.source.end,a.inline.raw(),a.top.raw(),a.size.width.raw(),a.size.height.raw()); }
                for i in l.pieces { answer.extend(format!("{i:?}").as_bytes()); }
            }
          }
        }
        if let Some(w)=sink.as_mut() {
            w.write_all(&(answer.len()as u64).to_le_bytes()).unwrap();
            w.write_all(&answer).unwrap();
        } else {
            let r=source.as_mut().unwrap();
            let mut size=[0;8];
            r.read_exact(&mut size).unwrap();
            stock.resize(u64::from_le_bytes(size)as usize,0);
            r.read_exact(&mut stock).unwrap();
            if stock!=answer {
                let at=stock.iter().zip(&answer).position(|(a,b)|a!=b).unwrap_or(stock.len().min(answer.len()));
                panic!("first difference at case {case} bits {bits} {text:?} mode {white_space:?} byte {at} stock {:?} adapted {:?}",stock.get(at),answer.get(at));
            }
        }
        total+=1;
    }
    if let Some(w)=sink.as_mut(){w.flush().unwrap();}
    println!("TE_GENERATED {total} {lines} {polls}");
}
