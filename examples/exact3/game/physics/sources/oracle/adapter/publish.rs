    let installed=w.try_resource::<R::Store>().is_some();
    let n=self.revisions.len().try_into().unwrap();
    let mut revisions=self.revisions.into_iter();
    let mut current=None;
    let mut state=[0;2];
    let mut saved=Vec::new();
    loop{
        match k::ps_publish(n,self.dirty,installed,&mut state).unwrap(){
            1=>{
                let r=revisions.next().unwrap();
                r.kept.receipt.settle_input(&mut inputs[r.input]);
                current=Some(r.kept);
            }
            2=>saved.push(current.take().unwrap()),
            3=>{w.insert_resource(R::Store::new(std::mem::take(&mut saved)));}
            4=>*budget=self.budget,
            0=>return,
            _=>unreachable!()
        }
    }
