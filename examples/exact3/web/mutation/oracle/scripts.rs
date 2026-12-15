// Bind the original script statements to caller-controlled collaborator
// results. Exercise the actual generated ABI, never a Rust mock of K.
mod k {include!(env!("BINDINGS"));}
use std::ops::Range;
struct Slot(u32);
struct Mutation {slot:Slot}
struct Facts {tx_split:bool}
struct Plan {mutations:Vec<Mutation>,facts:Facts}
struct Census {split_regions:bool}
#[derive(Default)]
struct Page {
    activation_view:Option<Range<usize>>,
    edit_activation:Option<String>,
    region_edits:Vec<Edit>,
}
struct Edit(usize,String,Option<String>);
impl Edit {
    fn at(pos:usize,original:&str,replacement:Option<String>)->Self{
        Self(pos,original.to_owned(),replacement)
    }
}
fn main(){
    let mut state=0xdefacedu32;
    let mut next=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);state^(state>>15)};
    let mut dst=[0;2048];
    let mut alt=[0;2048];
    let cases=1_000_000;
    for n in 0..cases {
        let reached:Vec<u32>=(0..next()%16).map(|_|next()%17).collect();
        let rows:Vec<_>=(0..next()%12).map(|_|k::WebMutationWrite{slot:next()%17,queued:0,follows:0}).collect();
        let plan=Plan{facts:Facts{tx_split:n&1!=0},mutations:rows.iter().map(|m|Mutation{slot:Slot(m.slot)}).collect()};
        let mut js=String::new();
        include!("slot-values.rs");
        let m=k::web_mutation_slots(&reached,&rows,rows.len() as u32,&mut dst).unwrap();
        assert_eq!(m,js.len() as i64);
        assert_eq!(&dst[..m as usize],js.as_bytes());

        let census=Census{split_regions:n&2!=0};
        let mut page=Page::default();
        let excluded:Vec<usize>=(0..reached.len()).filter(|_|next()&1==1).collect();
        let skip:Vec<_>=excluded.iter().map(|&i|i as u32).collect();
        let want:Vec<u32>=include!("restored.rs");
        let mut restored=[0;16];
        let m=k::web_mutation_restore(&reached,&skip,&mut restored).unwrap();
        assert_eq!(&restored[..m as usize],want);
        let id=next();
        let label:String=include!("label.rs");
        let m=k::web_mutation_label(id,&mut dst).unwrap();
        assert_eq!(&dst[..m as usize],label.as_bytes());
        let mut continuation=reached.clone();
        if n&1!=0 {continuation.reverse();}
        if n&4!=0 {continuation.pop();}
        assert_eq!(k::web_mutation_layout(&reached,&continuation).unwrap(),if reached==continuation{0}else{-35});
        let i=if n%3==0 {next() as usize}else{(next()%16) as usize};
        let init=["","函数(2)","n","aéz","\n😊"][next() as usize%5];
        js.clear();
        include!("slot-declaration.rs");
        let mut cut=[0];
        let m=k::web_mutation_slot_edit(i as u32,init.as_bytes(),census.split_regions as u8,&skip,&mut cut,&mut dst).unwrap();
        let at=cut[0] as usize;
        assert_eq!(&dst[..at],js.as_bytes());
        assert_eq!(&dst[at..m as usize],page.region_edits.first().and_then(|e|e.2.as_deref()).unwrap_or("").as_bytes());
        page.region_edits.clear();

        let head=init;
        let mut activation=head.to_owned();
        let view=["","é","()","函数(2)"][next() as usize%4];
        let remove="clear();";
        let tail_remove=(n&4!=0).then_some(0usize);
        let mut js=if tail_remove.is_some(){remove.to_owned()}else{String::new()};
        let start=js.len();
        js.push_str(init);
        let edit_tables=(n&8!=0).then_some(start..js.len());
        let (a,b)=edit_tables.clone().map_or((u32::MAX,u32::MAX),|t|(t.start as u32,t.end as u32));
        let adopt=js.len();
        js.push_str(view);
        js.push_str("})();</script>");
        let tail_length=js.len();
        include!("assembly.rs");
        let mut spans=[0;6];
        let m=k::web_mutation_assemble(head.as_bytes(),view.as_bytes(),js.as_bytes(),
            plan.facts.tx_split as u8,census.split_regions as u8,a,b,tail_remove.map_or(u32::MAX,|x|x as u32),
            adopt as u32,&mut spans,&mut alt,&mut dst).unwrap();
        assert_eq!(&dst[..m as usize],activation.as_bytes());
        let range=page.activation_view.unwrap_or(u32::MAX as usize..u32::MAX as usize);
        assert_eq!(&spans[..2],&[range.start as u32,range.end as u32]);
        if let Some(second)=page.edit_activation {assert_eq!(&alt[..spans[2] as usize],second.as_bytes());}
        else {assert_eq!(spans[2],u32::MAX);}
        let mut edits=page.region_edits.iter();
        if spans[3]!=u32::MAX {
            let edit=edits.next().unwrap();
            assert_eq!((spans[3] as usize,remove),(edit.0,edit.1.as_str()));
        }
        if spans[4]!=u32::MAX {
            let edit=edits.next().unwrap();
            assert_eq!((spans[4] as usize,&js[adopt..spans[5] as usize]),(edit.0,edit.1.as_str()));
        }else{assert_eq!(spans[5],u32::MAX);}
        assert!(edits.next().is_none());
    }
    println!("{cases}");
}
