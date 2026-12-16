// The reference model is the private Rust map and release list, with the
// capability data projected to the same equality fields as the ABI record.
use std::collections::BTreeMap;
use ffi as k;
type CapabilityInfo=k::SesCapability;
type Ticket=u64;
include!("reference_tables.rs");
mod linked {
    use super::*;
    include!("request.rs");
}

fn tables(i:usize,seed:u64,data:&[u8])->bool {
    edit_model::compare(seed);
    let name=String::from_utf8_lossy(data).into_owned();
    let old=Work{capability:CapabilityInfo{session:seed,owner:1,generation:1,ticket:seed%9,kind:i as u32%4},
                 target:name.clone(),method:"GET".into(),url:"/".into(),headers:vec![(name,"".into())],
                 body:data.to_vec(),forced:seed&1!=0,cacheable:false};
    let mut new=old.clone();
    new.capability.generation=2;
    match i%13 {
        0=>new.target.push('\0'),1=>new.method.clear(),2=>new.url.push('#'),
        3=>new.headers.push(("".into(),"".into())),4=>new.body.push(i as u8),
        5=>new.forced=!new.forced,6=>new.cacheable=true,7=>new.capability.ticket+=1,
        8=>new.capability=old.capability,9=>new.headers[0].1.push(' '),
        _=>(),
    }
    let matched=linked::same_request(&old,&new);
    assert_eq!(matched,same_request(&old,&new),"{i} {old:?} {new:?}");
    let mut next=old.clone();
    next.capability.ticket=(seed>>8)%9;
    let mut replacement=next.clone();
    replacement.capability.generation=3;
    let before=[old,next];
    let mut after=[new,replacement];
    let map=RestoredReleases::verified(&before,&after);
    let mut rows=[k::SesHostAlias::default();2];
    let mut n=0;
    let mut releases=vec![];
    let mut observed=[CapabilityInfo::default();2];
    let mut count=0;
    for (a,b) in before.iter().zip(&after) {
        n=u32::try_from(k::ses_host_link(&mut rows,n,&a.capability,&b.capability,linked::same_request(a,b)).unwrap()).unwrap();
        count=u32::try_from(k::ses_host_observe(&mut observed,count,&a.capability).unwrap()).unwrap();
    }
    remember_releases(&mut releases,&before);
    assert_eq!(releases,&observed[..count as usize],"{i} {before:?}");
    let rows=&rows[..n as usize];
    for a in &before {
        let c=&a.capability;
        assert_eq!(k::ses_host_position(&observed[..count as usize],c).unwrap() as usize,releases.iter().position(|x|x==c).unwrap()+1,"{i} {before:?}");
        assert_eq!(k::ses_host_translate(rows,c,false).unwrap(),*map.issued(c),"{i} {before:?} {after:?}");
    }
    let published=after.each_ref().map(|b|k::ses_host_translate(rows,&b.capability,true).unwrap());
    map.publish(&mut after);
    assert_eq!(published,after.map(|b|b.capability),"{i} {before:?}");
    matched
}

mod edit_model {
    use super::*;
    type SourceSplice=u32;
    struct SavedSplice {argument:bool,splice:SourceSplice}
    enum UndoEdit {Splice(SavedSplice),Barrier}
    struct AcceptedEdit {point:usize,source:Option<UndoEdit>}
    struct Held {edits:Vec<AcceptedEdit>,journal:Vec<()>,first_secure_type:Option<usize>}
    include!("edit_reference.rs");

    pub(super) fn compare(seed:u64) {
        let mut held=Held{edits:Vec::new(),journal:vec![();8],first_secure_type:((seed%9) as usize).checked_sub(1)};
        let mut rows=vec![];
        for i in 0..8 {
            let code=(seed>>(i*4))&15;
            if code==0 {continue}
            let slot=rows.len() as u32+1;
            let source=match code%4 {
                0=>None,
                1=>Some(UndoEdit::Barrier),
                x=>Some(UndoEdit::Splice(SavedSplice{argument:x==2,splice:slot})),
            };
            let saved=matches!(source,Some(UndoEdit::Splice(_)));
            let serial=seed.rotate_left(i);
            let row=k::ses_hosting_edit_row(serial,i+1,slot,saved).unwrap();
            assert_eq!((row.serial,row.checkpoint),(serial,i+1),"{seed}");
            rows.push(row);
            held.edits.push(AcceptedEdit{point:i as usize+1,source});
        }
        let index=(seed>>32)%10;
        let slot=k::ses_hosting_splice(&rows,index as u32).unwrap();
        let actual=slot.checked_sub(1).and_then(|i|argument_splice(std::slice::from_ref(&held.edits[i as usize]),index as usize));
        assert_eq!(actual,argument_splice(&held.edits,index as usize),"{seed}");
        let mut points=[k::SesHostPoint::default();9];
        points[8].first_secure=held.first_secure_type.map_or(0,|i|i as u32+1);
        let n=(seed>>12)%9;
        held.truncate_journal(n as usize);
        let kept=k::ses_host_rewind(&mut points,n as u32,&rows).unwrap();
        assert_eq!(held.edits.len(),kept as usize,"{seed}");
        assert_eq!(held.first_secure_type,points[n as usize].first_secure.checked_sub(1).map(|v|v as usize),"{seed}");
    }
}
