// Keep the World roots alive across the provider's changes iterator.
#[derive(Clone)]
pub(crate) struct SavedView{
    touching: exact_game_core::PagedMap<Pair,()>,
    metas: exact_game_core::PagedMap<ManifoldKey,ManifoldMeta3D>,
    baseline: exact_game_core::PagedMap<Pair,()>,
}
impl SavedView{
    pub(crate) fn capture(w:&World,metas:&exact_game_core::PagedMap<ManifoldKey,ManifoldMeta3D>)->Self{
        Self{touching:w.resource::<TouchingSet>().0.clone(),metas:metas.clone(),
            baseline:w.resource::<BaselineTouchingSet>().0.clone()}
    }
    pub(super) fn borrow_rows(&self,before:Option<&Self>,scan:u32)->Vec<[u32;8]>{
        let mut rows=vec![];
        let mut append=|k:ManifoldKey,phase:u32,live:bool|{
            rows.push([k.low.index,k.low.generation,k.high.index,k.high.generation,
                k.low_subshape,k.high_subshape,phase,live as u32]);
        };
        let pair=|p:Pair|ManifoldKey{low:p.low,high:p.high,..Default::default()};
        macro_rules! lend{
            ($map:ident,$phase:expr,$key:expr)=>{
                if scan&1!=0{
                    for (&k,_) in self.$map.iter(){append(($key)(k),$phase,true);}
                }
                if scan&2!=0{
                    self.$map.changes(&before.unwrap().$map,|k|{
                        append(($key)(k),$phase+1,self.$map.get(&k).is_some());
                    });
                }
            }
        }
        lend!(touching,0,pair);
        lend!(metas,2,|k|k);
        lend!(baseline,4,pair);
        rows
    }
}
// PROJECTION
impl SavedView{
    pub(super) fn refresh(&self,before:Option<&Self>,limits:Limits,reduced:bool,
        mut event:impl FnMut(ManifoldKey,bool))->Result<(),StepError>{
        let scan=kp::p3_saved_scan(before.is_some(),reduced).unwrap();
        let key=|i,g|joint_key(EntityKey{index:i,generation:g});
        let encode=|r:[u32;8]|kp::P3SavedRow{low:key(r[0],r[1]),high:key(r[2],r[3]),
            first:r[4],second:r[5],phase:r[6],live:r[7]};
        let rows:Vec<_>=self.borrow_rows(before,scan).into_iter().map(encode).collect();
        let mut changes=vec![encode([0;8]);rows.len()];
        let limit=limits.max_entity_slots;
        let result=kp::p3_saved_refresh(before.is_some(),reduced,limit,&rows,rows.len().try_into().unwrap(),
            &mut changes).unwrap();
        match result.status{
            0=>{}
            1=>return Err(StepError::Invalid("saved pair endpoints")),
            2=>return Err(StepError::Capacity{field:"max_entity_slots",required:result.required,limit:limit as u64}),
            code=>panic!("saved-pair loan refused: {code}"),
        }
        let unpack=|k:u64|EntityKey{index:(k>>32) as u32,generation:k as u32};
        for e in &changes[..result.count as usize]{
            event(ManifoldKey{low:unpack(e.low),high:unpack(e.high),
                low_subshape:e.first,high_subshape:e.second},e.live!=0);
        }
        Ok(())
    }
}
