// Supplemental differential cases for private stages, with the Rust
// library types used for every sum, margin, placement and overflow.
#[test]
fn boundary_boxes_and_wide_limits(){
    let mut seed=123567u32;
    let mut random=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);U::from_raw(seed as i32)};
    let mut s=BoxStyle{display:Display::Block,..Default::default()};
    let mut sp=ConstraintSpace::default();
    let mut metrics=Metrics::column_content(U::from_raw(420));
    for a in [AlignSelf::Auto,AlignSelf::Normal,AlignSelf::Stretch,AlignSelf::Start,AlignSelf::End,AlignSelf::Center]{
        for tag in [GridAlignment::Standard(a),GridAlignment::Safe(a)]{
            plain_align(tag);s.grid_item.justify_self=tag;child_style_ok(&s);
            s.grid_container.justify_items=tag;container(&metrics,&s,&sp,true);
        }
    }
    s.grid_container.justify_items=Default::default();s.grid_item.justify_self=Default::default();
    for n in 0..22{
        let mut c=s.clone();
        match n{
            1=>c.display=Display::Inline,
            2=>c.position=Position::Relative,
            3=>c.writing.direction=Direction::Rtl,
            4=>c.float=FloatSide::Left,
            5=>c.clear=ClearSide::Left,
            6..=9=>c.margin[n-6]=LengthValue::Auto,
            10=>c.display=Display::GridLanes,
            11=>c.display=Display::Flex,
            12=>c.display=Display::Grid,
            13=>c.overflow[0]=Overflow::Hidden,
            14=>c.overflow[1]=Overflow::Scroll,
            15=>c.align_content=AlignContent::End,
            16=>c.writing.mode=WritingMode::VerticalRl,
            17=>sp.writing.direction=Direction::Rtl,
            18=>sp.writing.mode=WritingMode::VerticalRl,
            19=>metrics.grows[0]=true,20=>metrics.size[1]=Some(Z),21=>metrics.min[1]=U::MAX,_=>{}
        }
        child_style_ok(&c);container(&metrics,&c,&sp,true);container(&metrics,&c,&sp,false);
        sp=ConstraintSpace::default();metrics=Metrics::column_content(U::from_raw(420));
    }
    for n in 0..768{
        let (x,y,l,r,h,off)=(random(),random(),random(),random(),random(),random());
        let mut m=LayoutSides::default();
        let mut f=Fragment{proof:HeightProof::Measured,..Default::default()};
        let (mut left,mut width,mut place)=(Z,U::MAX,Z);
        match n{
            0=>f.self_collapsing=true,1=>f.proof=HeightProof::Unproved,
            2=>f.provisional=Some(EstimateRevision(0)),3=>f.exclusions_out=Some(ExclusionSpaceId(0)),
            4=>m.top=U::from_raw(-1),5=>m.bottom=U::from_raw(-1),
            6=>f.overflow.y=U::from_raw(-1),7=>f.overflow.height=U::from_raw(1),
            8=>f.overflow.x=U::from_raw(-1),9=>{place=U::MAX;f.overflow.width=U::from_raw(1)},
            10=>{place=U::MAX;left=U::MAX;f.overflow.width=U::MAX},
            11=>{},
            _=>{f.overflow=LayoutRect{x,y,width:r,height:h};f.size.height=off;place=x;left=l;width=h}
        }
        child_placed_ok(&f,&s,m,place,width,left);
        let mut acc=LayoutRect{x,y,width:h,height:l};
        let rect=LayoutRect{x:off,y:l,width:r,height:h};
        if has_scrollable_area(rect){
            let origin=point(x.min(x+off),y.min(y+l));
            let before=acc;
            acc=LayoutRect{x:origin.x,y:origin.y,width:(x+h).max(x+off+r)-origin.x,height:(y+l).max(y+l+h)-origin.y};
            trace(&rect_row(before,rect,point(x,y)),&[w(acc.x),w(acc.y),w(acc.width),w(acc.height)]);
        }
        let p=margin(Default::default(),l);
        let c=LayoutSum::from_raw(match n%3{0=>i64::MAX,1=>i64::MIN,_=>off.raw() as i64});
        advanced(&advance_row(c,x,y,h,p,r,n),c.add_unit(x-y).add_unit(h),margin(p,r),n+1);
        trace(&finish_row(x,y,p,r,l,false),&[1,w(LayoutSum::ZERO.add_unit(x).add_unit(y).add_unit(sum(margin(p,r))).sub_unit(l).saturate_to_unit())]);
        trace(&[37,w(x),w(y),w(l),w(r)],&[w(x+y+l+r)]);
    }
}
#[test]
fn private_progress_and_credit(){
    for n in [0,1,2,15,16,17,31,32,33,35,47,48,49,80,255,1431655763,1431655764,1431655765,u32::MAX]{
        let needed=n.saturating_mul(3).saturating_add(4);
        for b in [0,needed-1,needed,u32::MAX]{
            trace(&[13,n,b],&[needed,(b>=needed) as u32]);
            for first in [0,n/2,n]{
                let need=(n-first).min(32)*3+4;
                for credit in [need-1,need,need+1]{trace(&[48,n,first,credit],&[need,(credit>=need) as u32])}
            }
        }
        trace(&[49,n],&[n.saturating_mul(3).saturating_add(3)]);
        if n>255{continue}
        for first in [0,1,16,n,n+1]{
            for len in [0,n,n+1]{
                let same=len==n;
                let end=first+1;
                let row=[23,first,len,n,end];
                if first>len||n==0{trace(&row,&[])}else{
                    trace(&row,&[if same{2}else{1},if same{end}else{n},(first>0) as u32,first.saturating_sub(1),n-1])
                }
                for index in [first,end,n]{
                    trace(&[24,index,n,end,same as u32],&[if index==n{1}else if same&&index>=end{2}else if index<end{3}else{4}]);
                }
            }
        }
        for edge in [false,true]{
            for back in [false,true]{
                for step in [0,1,15,16,17,n]{
                    for len in [n,n+1]{
                        let row=[17,n,len,edge as u32,back as u32,step];
                        if !edge&&len!=n{trace(&row,&[])}
                        else if edge&&n<=32{trace(&row,&[3])}
                        else if let Some(idx)=(0..if n<=32{n}else{16}).nth(step as usize){
                            trace(&row,&[1,if back{n-1-idx}else{idx},step+1])
                        }else{trace(&row,&[if n>32{0}else{2}])}
                    }
                }
            }
        }
        for prev in [0,1]{
            for have in [0,1]{
                for index in [0,1,15,16,17,32,n]{
                    trace(&[50,prev,n,prev,have,1,have,index,16],&[(prev==1&&n>=16) as u32,(prev==0||have!=0) as u32,(have==0) as u32,if index<=16{1}else if index<n{2}else{0}]);
                }
            }
        }
        for change in 0..6{
            let a=NodeKey{index:3,generation:5};
            let mut b=a;
            if change==1{b.index+=1}if change==2{b.generation+=1}
            let old=Epoch(100);
            let now=Epoch(match change{3=>101,4=>100+(1<<32),_=>100});
            for first in [None,Some(0),Some(n as usize)]{
                let input=dirty_row(first,0,n as usize,change==5,a,b,old,now);
                let dirty=change==5||a!=b||old!=now;
                let next=if dirty{first.or(Some(n as usize))}else{first};
                if dirty&&n-next.unwrap() as u32>=16{trace(&input,&[])}else{
                    trace(&input,&[1,next.is_some() as u32,next.unwrap_or(0) as u32,if dirty{n}else{0},n+1])
                }
            }
        }
    }
    for disp in [Display::Block,Display::Flex,Display::Grid,Display::GridLanes,Display::InlineFlex,Display::InlineGrid,Display::InlineGridLanes,Display::Table]{
        for a in [None,Some(U::MAX)]{for b in [None,Some(U::from_raw(32))]{
            for back in [false,true]{
                let base=if back{super::alignment_baseline(disp,Baselines{first:a,last:b})}else{a};
                trace(&[16,1,1,0,a.is_some() as u32,opt(a),back as u32,disp as u32,b.is_some() as u32,opt(b),12],
                      &[if base.is_some(){2}else{1},opt(base.map(|v|U::from_raw(12)+v))]);
            }
        }}
    }
    for n in 0..128u32{
        let bit=|i:u32|(n>>i)&1;
        let (a,b,c,d,e,f,g)=(bit(0),bit(1),bit(2),bit(3),bit(4),bit(5),bit(6));
        trace(&[25,a,b],&[(a==0&&b==0) as u32]);
        trace(&[28,a,b,c],&[(a!=0||b!=0||c!=0) as u32]);
        trace(&[10,a,b,c,d+e],&[(a==0&&b!=0&&c==0&&d+e<2) as u32]);
        trace(&[16,0,b,c],&[c]);trace(&[16,a,0,c],&[c]);
        for tag in 0..5{
            let row=[26,tag,a,b,22,(-9i32) as u32];
            match tag{
                0 if a==0&&b==0=>trace(&row,&[0,0,1,0,0,1,22,(-9i32) as u32]),
                0=>trace(&row,&[0,0,1,0,b]),
                3=>trace(&row,&[3,1,1,1]),
                _=>trace(&row,&[tag])
            }
        }
        for mode in [0,2,3,5]{
            for budget in [2,3]{
                let row=[27,mode,a,b,c,d,e,0,0,f,1,g,budget,1];
                let v=if a==0||b==0{if mode==3{4}else{0}}
                    else if c==0&&(d!=0||e!=0){if mode==5{0}else{4}}
                    else if (mode==2||mode==5)&&f>0&&g==1{1}
                    else if mode==5&&budget<3{0}else if f==0{2}else{3};
                trace(&row,&[v]);
            }
        }
        let p=MarginStrut{positive:U::from_raw(13),negative:U::from_raw(-9)};
        let m=if a==0{U::from_raw(-1)}else{Z};
        let bottom=if b==0{U::from_raw(-1)}else{U::from_raw(17)};
        let row=[18,d,0xffffffff,c,w(m),w(bottom),13,w(p.negative),w(U::MAX),w(U::MAX)];
        if d==0{trace(&row,&[0xffffffff,0xffffffff,0,0,1])}
        else if m<Z||bottom<Z||c!=0{trace(&row,&[])}
        else{let s=margin(p,bottom);trace(&row,&[0xfffffffe,0,w(s.positive),w(s.negative),1])}
        let margin=LayoutSides{left:U::MAX,top:m,bottom,..Default::default()};
        let off=(c!=0).then_some(U::from_raw(-200));
        let lead=if b!=0{sum(p)}else{off.unwrap_or(sum(p))};
        trace(&offset_row(U::MAX,margin,Z,p,b!=0,off,d!=0),&[w(U::MAX),if d!=0{0}else{w(lead)},w(lead)]);
    }
}

#[test]
fn private_cold_poll_and_publication(){
    for k in 0..1024u32{
        let flag=|i:u32|(k>>i)&1;
        let (a,b,c,d,e,f,g,h,i,j)=(flag(0),flag(1),flag(2),flag(3),flag(4),flag(5),flag(6),flag(7),flag(8),flag(9));
        let n=k%35;
        let prev=[0,1,n,n+1][(k%4) as usize];
        let r=[14,prev,n,a,b+1,2,1,c];
        let mut response=[0,prev,2,1,0];
        if prev<n{
            response[1]+=1;
            if a==Display::None as u32{response[0]=1}
            else if c==0&&b+1==Position::Absolute as u32{response[0]=2;response[3]+=1}
            else{response[0]=3;response[2]+=1;response[4]=2}
        }
        trace(&r,&response);
        trace(&[15,a,b,c],&[if a==0{1}else if b==0&&c!=0{2}else{0}]);
        let patch=a!=0&&b==0&&c==0&&d==0;
        let serial=if e==0{0}else if patch&&f==0&&g!=0&&h!=0&&i!=0{2}else{1};
        trace(&[29,a,b,0,c,0,d,0,e,f,g,h,i,j],&[patch as u32,serial,e*j]);
        let depth=[0,10,11,12,13][(k%5) as usize];
        let display=[Display::Block,Display::Grid,Display::GridLanes,Display::Flex,Display::Table][(k%5) as usize];
        let r=[30,a,b,c,d,e,display as u32,f,depth,g];
        let reply=if a!=0{1}else if b!=0{2}else if c!=0{4}else if d==0{0}else if e==0{if g==0{6}else{5}}else{
            match display{Display::Block if f==0=>3,Display::Grid|Display::Flex|Display::GridLanes=>4,_=>0}
        };
        trace(&r,&[reply,if reply==3{depth+1}else{0}]);
        trace(&[31,a,b,depth,c,d],&[if b!=0{2}else if a==0&&depth<12&&c==0&&d==0{1}else{0}]);
        trace(&[32,a,b,c,d,e,0,0,0,0,f,g,h],&[(a!=0&&(b==0||c==0)) as u32,if d==0{1}else if e==0{2}else{3},0,f*g*h]);
        let neg=-13i32 as u32;
        trace(&[33,15,neg,a,neg*b,c,d,e,f,g],&[2,(a==0&&b==0) as u32,
            if a==0&&b==0{15}else{0},if a==0&&b==0{neg}else{0},neg*b,b*u32::MAX,c*(1-d)*e,f*g]);
        let line=if a==0&&b!=0{(1,26)}else{(a,10)};
        let last=if c==0{(d,12)}else{(1,31)};
        let leading=if e==0{(6,0,6)}else if g!=0{(14,neg,1)}else{(6,0,19)};
        trace(&[34,15,a,10,b,11,d,12,c,16,6,0,6,e,f,g,7,neg,14,0,10,19],&[
            line.0,line.1,last.0,last.1,leading.0,leading.1,leading.2,e*g,if g==0{1}else{f},14*g,neg*g,1-g]);
        let collapse=a==0&&b==0&&c!=0;
        let tail=if collapse{(17,neg)}else if a==0&&d!=0&&(e==f||g>=e){(11,neg)}else{(0,0)};
        trace(&[36,a,b,c,17,0,11,neg,d,e,f,g,0,20,h,30,i,j,1,b],&[collapse as u32,tail.0,tail.1,20+10*h,i*j*b]);
        trace(&[41,a,b,15,neg,c,4,d,e,f,g],&[(a==0&&b!=0) as u32,15*(1-a)*b,neg*(1-a)*b,if c!=0{4}else{2},(d!=0&&e==f&&g!=0) as u32]);
        let mut row=[11,a,b*7,0,0,0,0,0,0,0];
        row[4+(k as usize%6)]=c;
        trace(&row,&[if a==0&&b==0{2}else if c==0{1}else{0}]);
        let leaf=k%5;
        trace(&[51,a,b,leaf,c,d,e,f,g,h,i],&[(a==0&&b!=0&&leaf==2) as u32,c*(1-d)*(1-e),
            (f!=0||(c!=0&&g!=0)) as u32,h*(1-i),0,0,0,0,1-c]);
        trace(&[52,1+a,b,c,d,leaf],&[(a!=0&&b!=0&&c==0&&d!=0&&leaf!=1&&leaf!=3) as u32]);
        let idx=k%7;
        trace(&[53,a,idx,b,c,d],&[if a!=0{0}else if b==0{1}else if idx>=5{3}else if idx>=3&&(c!=0||d!=0){2}else{1}]);
    }
}
#[test]
fn private_measurement_and_abspos(){
    let mut seed=748102u32;
    let mut random=||{seed=seed.wrapping_mul(1103515245).wrapping_add(12345);U::from_raw(seed as i32)};
    for k in 0..1536u32{
        let flag=|i:u32|(k>>i)&1;
        let (a,b,c,d,e,f,g,h,i,j)=(flag(0),flag(1),flag(2),flag(3),flag(4),flag(5),flag(6),flag(7),flag(8),flag(9));
        let (x,y,l,r,z,m)=(random(),random(),random(),random(),random(),random());
        let sizing=if a!=0{BoxSizing::BorderBox}else{BoxSizing::ContentBox};
        let content=|v:U|match sizing{BoxSizing::BorderBox=>(v-l).max(Z),BoxSizing::ContentBox=>v.max(Z)};
        let low=if b==0{Z}else{content(x)};
        let high=if c==0{U::MAX}else{content(y)};
        let known=if e!=0{Some((m-l).max(Z))}else if d!=0{Some(content(z))}else{None};
        trace(&[38,sizing as u32,w(l),b,w(x),c,w(y),d,w(z),e,w(m)],&[w(low),w(high),known.is_some() as u32,opt(known.map(|v|v.min(high).max(low)))]);
        let max_w=if e!=0{x}else{m};let nat=if f!=0{y}else{z};
        let width=if a!=0{l}else{max_w.min(r).max(x)};
        let height=if b!=0{r}else{nat.min(l).max(y)};
        let row=[39,a,w(l),b,w(r),w(x),w(r),w(y),w(l),w(max_w),w(nat)];
        if a==0&&width!=max_w{trace(&row,&[1,w(width),b,w(r)])}
        else{trace(&row,&[if b==0&&height!=nat{2}else{0},w(width),1,w(height)])}
        trace(&[40,w(x),w(y),w(l),w(r),a,w(z),w(m),w(l),b],&[w(x+l),w(y+r),a,if a!=0{w(z+m+l)}else{0},b]);
        let depth=11+a;
        let row=[42,depth,b,c,d,e,f,g,h,w(x),w(y),w(l),w(r),w(m),w(z)];
        if depth>=12||b==0||c==0||d!=0||(e==0&&f==0&&g==0&&h==0){trace(&row,&[])}
        else{trace(&row,&[1,w(x),w(y),w(l-x-r),w(m-y-z)])}
        let style=BoxStyle{box_sizing:sizing,..Default::default()};
        let row=[44,b,c,d,w(l),e,w(r),w(x),w(y),w(z),w(m),sizing as u32,i,w(l),j,w(r)];
        if d==0&&e==0{trace(&row,&[])}
        else if c!=0&&d!=0&&e!=0{
            let fill=(x-l-r-y-z).max(Z);
            let min=if i!=0{style.specified_border_size(l,b as usize,m)}else{m};
            let max=if j!=0{style.specified_border_size(r,b as usize,m)}else{U::MAX};
            trace(&row,&[2,w(fill),w(fill.min(max).max(min))])
        }else{trace(&row,&[(b!=0||c==0) as u32,w(x)])}
        let offset=if d!=0{Some(x+l+z)}else if e!=0{Some(x+y-r-m-z)}else{None};
        trace(&[45,d,w(l),e,w(r),w(x),w(y),w(m),w(z),w(z)],&[offset.is_some() as u32,opt(offset)]);
    }
    for n in 0..23{
        let mut r=[46,2,3,2,3,11,11,0,0,0,0,1,1,140,140,1,1,0,0,0,140,65,65];
        if n!=0{r[n]^=1}
        pass(&r,n==0||n==9||n==10);
    }
    for n in 0..32{
        let mut r=[0;40];r[0]=43;r[1]=2;r[2]=2;r[24]=1;
        if n!=0{r[n]^=1}
        pass(&r,!matches!(n,1|2|5|6|7|9|10|11|12|16|22|23|24|25|30|31));
    }
}

#[test]
fn collapse_end_thresholds(){
    for c in [i64::MIN,-1,0,1,17,12345,i64::MAX]{
        let cursor=LayoutSum::from_raw(c);
        for start in [U::MIN,Z,U::MAX]{
            for tail in [U::MIN,U::from_raw(-1),Z,U::from_raw(1),U::MAX]{
                let p=margin(MarginStrut::default(),tail);
                for separate in [false,true]{for can in [false,true]{for adjoins in [false,true]{
                    let mut end=cursor;
                    if (separate||!can)&&!adjoins{end=end.add_unit(sum(p))}
                    trace(&[35,c as u32,(c>>32) as u32,w(p.positive),w(p.negative),separate as u32,can as u32,adjoins as u32,w(start)],
                        &[w(end.sub_unit(start).saturate_to_unit())]);
                }}}
            }
        }
    }
}

#[test]
fn absolute_child_admission(){
    for display in [Display::Block,Display::Inline,Display::Grid,Display::GridLanes,Display::Flex,Display::InlineGrid,Display::Table]{
        for position in [Position::Absolute,Position::Fixed,Position::Relative]{
            for x in [Overflow::Clip,Overflow::Visible,Overflow::Hidden,Overflow::Auto,Overflow::Scroll]{
                for y in [Overflow::Clip,Overflow::Visible,Overflow::Hidden,Overflow::Auto,Overflow::Scroll]{
                    let s=BoxStyle{display,position,overflow:[x,y],..Default::default()};
                    let mut r=style_row(43,&s);r[24]=1;
                    pass(&r,position==Position::Absolute&&matches!(display,Display::Block|Display::Flex|Display::Grid|Display::GridLanes|Display::Inline)
                        &&s.overflow.iter().all(|axis|matches!(axis,Overflow::Visible|Overflow::Clip|Overflow::Hidden)));
                }
            }
        }
    }
}
