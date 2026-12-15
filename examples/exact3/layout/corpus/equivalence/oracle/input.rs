// Serialize typed properties and scalar text without classifying eligibility.
fn outline(n:&Node,depth:i32,rows:&mut Vec<i32>,props:&mut Vec<i32>,x:&mut Vec<i32>,text:&mut Vec<i32>){
    let tag=match n.element {
        Element::Div=>0,Element::Span=>1,Element::Button=>2,
        Element::Image(_)=>3,Element::Svg(_)=>4,Element::EmptyImage=>5,
    };
    let at=text.len();
    text.extend(n.text.chars().map(|c|c as i32));
    rows.extend([depth,tag,props.len() as i32,n.properties.len() as i32,at as i32,(text.len()-at) as i32]);
    for prop in &n.properties{props.extend(crate::lc_styles::pack(prop,x));}
    for child in &n.children{outline(child,depth+1,rows,props,x,text);}
}

fn box_input(n:&Node)->(i32,i32,i32,Vec<i32>){
    let mut p=vec![];
    for prop in &n.properties{p.extend(crate::lc_styles::pack(prop,&mut vec![]));}
    if n.element==Element::Button {
        let (s,_)=n.computed(Default::default(),&exact_layout::TextStyle::default(),Display::Block);
        let [t,r,b,l]=s.padding.map(|v|match v{
            exact_layout::LengthValue::Px(x) if x.fract()==0.=>Some(x as i32),
            _=>None,
        });
        let x=l.zip(r).map(|(l,r)|l+r+(s.border.left+s.border.right).raw()/64);
        let y=t.zip(b).map(|(t,b)|t+b+(s.border.top+s.border.bottom).raw()/64);
        (2,x.unwrap_or(-1),y.unwrap_or(-1),p)
    }else{
        (if matches!(n.element,Element::Image(_)){3}else{0},0,0,p)
    }
}

fn frame_tape(v:&Frames)->Vec<i32>{
    let mut out=vec![v.len() as i32;1+v.len()];
    for (i,f) in v.iter().enumerate(){
        out[1+i]=out.len() as i32;
        let Some(f)=f else{out.push(0);continue;};
        out.extend([1,4]);out.extend(f.rect);
        if let Some(port)=f.port {out.push(4);out.extend(port)}else{out.push(-1)}
        out.push(2);out.extend(f.scroll);
        for a in [&f.text,&f.fragments,&f.pieces]{
            if let Some(rects)=a{
                out.push((4*rects.len()) as i32);
                for r in rects{out.extend(*r);}
            }else{out.push(-1);}
        }
    }
    out
}
