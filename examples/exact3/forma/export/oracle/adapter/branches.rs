mod projection {
    // design codec
    pub(super) fn axis_packet(f:&crate::Folding)->Vec<u8>{
        let mut s=Tape(vec![0;8]);
        s.list(4,&f.design.axes,|s,p,x|{
            let a=s.obj(p,5);s.at(a,&x.name);s.word(a+12,x.under_dark as u32);s.strings(a+16,&x.values)
        });
        s.0
    }
    pub(super) fn branch_packet(t:&Token,under:&[&str],modes:&super::Modes)->Vec<u8>{
        let mut s=Tape(vec![0;12]);s.token(0,t);
        s.list(4,under,|s,p,w|s.text(p,w));
        s.list(8,modes,Tape::pair);
        s.0
    }
}
pub(crate) fn contexts(f:&Folding)->Vec<Context>{
    let input=projection::axis_packet(f);
    (0..2*f.tuples).map(|i|{
        let buf=refs::receive(|dst|laser_forma::forma_export_contexts(&input,u32::try_from((i/2)).unwrap(),(i%2) as u32,dst).unwrap());
        let mut r=crate::View(&buf);
        let name=r.text();
        let mut modes=vec![];
        while !r.0.is_empty(){modes.push((r.text(),r.text()))}
        Context{name,modes,tuple:i/2,dark:i%2!=0}
    }).collect()
}
pub(crate) fn label(f:&Folding,k:usize)->String{
    let input=projection::axis_packet(f);
    String::from_utf8(refs::receive(|dst|laser_forma::forma_export_contexts(&input,u32::try_from(k).unwrap(),2,dst).unwrap())).unwrap()
}
pub(crate) fn branch(t:&Token,under:&[&str],modes:&Modes,dark:bool)->Option<usize>{
    let data=projection::branch_packet(t,under,modes);
    (laser_forma::forma_export_branch(&data,dark).unwrap() as usize).checked_sub(1)
}
fn source<'a>(f:&Folding,t:&'a Token,modes:&[(String,String)],dark:bool)->&'a str{
    let under:Vec<_>=f.design.axes.iter().filter(|a|a.under_dark).map(|a|a.name.value.as_str()).collect();
    branch(t,&under,&modes.to_vec(),dark).map_or(&t.value.value,|w|&t.whens[w].value.value)
}
pub(crate) fn split_sides(text:&str,dial:bool)->Option<[String;2]>{
    let buf=refs::receive(|dst|laser_forma::forma_export_sides(text.as_bytes(),dial,dst).unwrap());
    let mut v=crate::View(&buf);
    (!v.0.is_empty()).then(||[v.text(),v.text()])
}
fn sides_of(text:&str)->Option<[String;2]>{split_sides(text,false)}
