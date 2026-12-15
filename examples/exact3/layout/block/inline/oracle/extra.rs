#[test]
fn inline_windows(){
    let mut state=0x76543210u32;
    let mut next=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);state};
    for prefix in [0,1,1020,1021,1022,1023,1024,1025,2047]{
        for tail in ["","x","ü","⇾","🗂"]{
            let s=format!("{}{}","a".repeat(prefix),tail);
            let mut at=0;
            loop{
                let source=next()%8192;
                let end=s.floor_char_boundary((at+1024).min(s.len()));
                trace(text_row(&s,at,source as usize),&[end as u32,(end<s.len()) as u32,source+s[at..end].len() as u32]);
                if end==s.len(){break}
                at=end;
            }
        }
    }
    for limit in [0,1,2,u32::MAX]{
        for spent in [0,1,u32::MAX]{
            for cost in [0,1,2,u32::MAX]{
                let mut b=Budget::new(limit);b.spent=spent;
                let paid=b.charge(cost);
                trace(packet(&[25,limit,spent,cost]),&[paid as u32,b.remaining,b.spent]);
            }
        }
    }
    for _ in 0..2048{
        let mut val=||U::from_raw(next() as i32);
        let (lo,hi,margin,current)=(val(),val(),val(),val());
        trace(packet(&[24,w(margin),w(lo),w(hi),w(current)]),&[w(current.max(lo+margin)),w(hi+margin)]);
        let (left,right,top,bottom)=(val(),val(),val(),val());
        let m=LayoutSides{top,right,bottom,left};
        let (offer,minimum,maximum)=(val(),hi.min(lo),hi.max(lo));
        let mode=match next()%3{0=>WritingMode::HorizontalTb,1=>WritingMode::VerticalLr,_=>WritingMode::VerticalRl};
        let parent=Writing{mode,..Default::default()};
        let inner=logical::LogicalMargins::from_physical(parent,m);
        let mut child=BoxStyle::default();
        if next()%2==0{child.writing=parent;}
        let mm=MinMaxSizes{min_content:minimum,max_content:maximum};
        let available=match next()%3{0=>Available::Definite(offer),1=>Available::MinContent,_=>Available::MaxContent};
        let mut result=[0;3];
        let width=match available{Available::Definite(v)=>{
            let size=v-inner.inline_low-inner.inline_high;result[2]=w(size.max(Z));size
        },Available::MinContent=>minimum,Available::MaxContent=>maximum};
        if !logical::is_orthogonal(parent,child.writing){
            result[0]=1;result[1]=w(maximum.min(width).max(minimum));
        }
        trace(shrink_row(parent,&child,m,mm,available),&result);
    }
}
