mod packet {
    // codec
}
use crate::export::refs::receive;
use laser_forma as k;
use crate::View;

pub(crate) fn candidate(cur:&Folding,decl:&Token,written:&str,tuples:&[(Modes,[String;2])],changed:&dyn Fn(&str)->bool,want:&dyn Fn(&str)->Option<String>,branch:Branch)->Option<Candidate>{
    let mut rows=vec![];
    for (modes,sides) in tuples{
        for (side,name) in sides.iter().enumerate(){
            let line=branch(modes,side!=0).map_or(&decl.value.value,|i|&decl.whens[i].value.value);
            let moved=changed(name);
            rows.push((line.clone(),moved,moved.then(||want(name)).flatten()));
        }
    }
    let id=k::forma_export_candidate(&packet::offers(cur,&rows)).unwrap();
    let i=(u32::try_from(id&0xffff_ffff).unwrap()).checked_sub(1)? as usize;
    Some(Candidate{token:written.into(),dial:cur.design.dials[(id>>32) as usize-1].name.value.clone(),value:rows[i].2.clone()?})
}
