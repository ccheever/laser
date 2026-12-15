fn control_tape(c:&controls::C,v:&mut Vec<i32>){
    use controls::{Extra,Part};
    assert!(!c.span);
    for p in &c.properties{
        let mut x=vec![];
        let [k,t,a,b,_,n]=pack(p,&mut x);
        v.extend([k,t,a,b,n]);
        v.extend(x);
    }
    for extra in &c.extra{
        match extra{
            Extra::AutoRatio(w,h)=>v.extend([-3,*w as i32,*h as i32,0,0]),
            Extra::Float(f)=>v.extend([-4,*f as i32,0,0,0]),
            _=>unreachable!(),
        }
    }
    v.push(-1);
    for part in &c.parts{
        if let Part::Box(child)=part{control_tape(child,v)}else{unreachable!()}
    }
}
