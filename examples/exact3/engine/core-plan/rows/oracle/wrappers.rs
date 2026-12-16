// The same leaf model as the reference trace. Use the actual K map,
// run patch and Recurring adapter, including its candidate string loans.
mod adapted {
    use super::{native as abi, Value, Keyed, KeptTrait, Turn, Placed, subtree, prefix};
    #[allow(unused_imports)] mod storage {include!("abi/store.rs");}
    mod index {include!("adapted_index.rs");}
    mod runs {include!("adapted_runs.rs");}
    struct Payload(usize);
    impl Payload {
        fn slots(&self)->Vec<usize>{vec![self.0]}
        fn slot(&self,i:usize)->usize{assert_eq!(i,0);self.0}
    }
    use super::batches::Batch;
    struct Kept{identity:String,batch:alloc::rc::Rc<Batch>,payload:Payload}
    include!("batch_kept.rs");
    struct Rows{at:index::PositionMap,kept:Vec<Kept>,width:Option<usize>,duplicates:bool,positions:bool,path:String}
    struct Patch{runs:Option<runs::RunPatch>,kept:Vec<(String,Option<Kept>)>,dropped:Vec<usize>,replaced:Vec<String>}
    struct Recurring<'a>(&'a Rows,std::cell::Cell<u64>);
    impl Recurring<'_>{fn visit(&self){self.1.set(self.1.get()+1);}}

    pub(super) fn wide(){
        let edge=1usize<<32;
        let old=super::runs::RunPatch{runs:vec![(3,0,1)],len:1,inserted:vec![]};
        let got=runs::RunPatch::new(1,&runs::triples(&old.runs),&[],&[]);
        for i in [3,edge-1,edge,edge+3] {
            assert_eq!(got.map_old(i),old.map_old(i),"map_old({i})");
        }
        for i in [3,edge-1,edge,edge+3] {
            let mut at=index::PositionMap::default();
            let mut original=super::index::PositionMap::default();
            at.insert("k",i);
            original.insert("k",i);
            assert_eq!(got.index_of("k",&at),old.index_of("k",&original));
            let original_patch=super::runs::RunPatch{runs:vec![(i,0,1)],len:1,inserted:vec![]};
            let patch=runs::RunPatch::new(1,&runs::triples(&original_patch.runs),&[],&[]);
            assert_eq!(patch.view().triples,[i as u64,0,1]);
            assert_eq!(patch.map_old(i),original_patch.map_old(i));
            assert_eq!(patch.index_of("k",&at),original_patch.index_of("k",&original));
            assert_eq!(patch.index_of("missing",&at),None);
            let huge=super::runs::RunPatch{runs:vec![(0,0,i+1)],len:i+1,inserted:vec![]};
            let wide=runs::RunPatch::new(huge.len,&runs::triples(&huge.runs),&[],&[]);
            assert_eq!(wide.view().len,huge.len);
            assert_eq!(wide.map_old(i),huge.map_old(i));
            assert_eq!(wide.index_of("k",&at),huge.index_of("k",&original));
        }
    }

    pub(super) fn compare(old:&super::Rows, inputs:&[(usize,usize,usize)],keyed:&[(usize,Keyed)],
                          original:&super::Patch,want:&[usize],visits:u64){
        let mut at=index::PositionMap::default();
        let kept=old.kept.iter().enumerate().map(|(i,k)|{
            at.insert(&k.identity,i);
            Kept{identity:k.identity.clone(),batch:Batch::new().publish(
                k.key.clone(),k.item.clone(),k.key_bytes,k.bytes,k.own,k.nested.len()),payload:Payload(i)}
        }).collect();
        let r=Rows{at,kept,width:old.width,duplicates:old.duplicates,positions:old.positions,path:old.path.clone()};
        let mut p=Patch{runs:None,kept:vec![],dropped:vec![],replaced:vec![]};
        let k=Recurring(&r,Default::default());
        let reference=original.runs.as_ref().unwrap();
        let (ops,placed)=r.structure_runs(&Turn(&()),inputs,reference.len,keyed,&k,&mut p);
        let mut moves=placed.iter();
        let mut edits=vec![];
        for op in ops{
            match op{
                Placed::Delete(i)=>edits.extend([1,i,0,0]),
                Placed::Move{id,to}=>{
                    let (at,Placed::Move{id:j,to:k})=moves.next().unwrap() else{panic!()};
                    assert_eq!((*j,*k as usize),(id,*at));
                    edits.extend([2,id,to as usize,*at]);
                }
                _=>panic!()
            }
        }
        assert!(moves.next().is_none());
        assert_eq!(edits,want);
        assert_eq!(k.1.take(),visits);
        assert_eq!(p.replaced,original.replaced);
        assert_eq!(p.dropped,original.dropped);
        for (_,id) in &reference.inserted{p.kept.push((id.clone(),None));}
        let run=p.runs.unwrap();
        assert_eq!(run.identities(&r.kept,&p.kept),reference.identities(&old.kept));
        for id in reference.identities(&old.kept).into_iter().chain(["missing"]){
            assert_eq!(run.index_of(id,&r.at),reference.index_of(id,&old.at));
        }
        let tracker=super::Recurring(old,Default::default());
        assert_eq!(k.unique_len(false),tracker.unique_len(false));
        // The linked page path asks for the prefix length and looks up
        // new identities before accepting a suffix. Neither visits a row.
        assert_eq!(k.unique_len(true),tracker.unique_len(true));
        for (_,added) in keyed {
            assert_eq!(k.identity_index(&added.identity),tracker.identity_index(&added.identity));
        }
        assert_eq!(k.1.get(),0);
        assert_eq!(tracker.1.get(),0);
        for (i,key) in old.kept.iter().enumerate(){
            assert_eq!(run.map_old(i),reference.map_old(i));
            assert_eq!(k.identity_index(&key.identity),tracker.identity_index(&key.identity));
            assert_eq!(k.identity(i,&key.key),tracker.identity(i,&key.key));
            assert_eq!(k.stands(i,&key.item),tracker.stands(i,&key.item));
            assert_eq!(k.at(i),tracker.at(i));
            assert_eq!(k.1.take(),tracker.1.take());
        }
    }
}
