        let snapshot=self.view.scene.snapshot();
        let revision=snapshot.header.revision;
        let fits=snapshot.rows::<exact_scene::ViewportFit>();
        match k::ce_viewport_fit_source(revision,fits.len() as _).unwrap(){
            0=>false,
            1=>self.plan.bindings.iter().any(|b|{
                let cover=exact_core_plan::native_tables::literal_viewport_cover(&self.plan,&b);
                k::ce_viewport_cover(revision,true,cover).unwrap()==1
            }),
            2=>fits.values().next().is_some_and(|(row,_)|
                k::ce_viewport_cover(revision,true,row.cover!=0).unwrap()==1),
            3=>{
                for node in snapshot.all_reading_order(){
                    let fit=snapshot.row::<exact_scene::ViewportFit>(node);
                    match k::ce_viewport_cover(revision,fit.is_some(),fit.is_some_and(|(r,_)|r.cover!=0)).unwrap(){
                        2=>continue,answer=>return answer==1
                    }
                }
                false
            }
            _=>unreachable!()
        }
