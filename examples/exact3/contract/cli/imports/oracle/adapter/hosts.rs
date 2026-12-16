    fn hosts(&self) -> Vec<((usize,usize),Vec<Part>)> {
        let parts:Vec<_>=self.units.iter().enumerate().flat_map(|(i,u)|
            u.parts.iter().map(move |p|((i,p.component),*p))).collect();
        let raw:Vec<_>=parts.iter().map(|&((host,component),_)|
            [host.to_be_bytes(),component.to_be_bytes()].concat()).collect();
        let (ids,order)=key_rows(false,raw.iter().map(Vec::as_slice));
        let mut groups=vec![Vec::new();parts.len()];
        for (id,(_,part)) in ids.into_iter().zip(&parts) {
            groups[id as usize].push(*part);
        }
        order.into_iter().map(|id|{
            let i=id as usize;
            (parts[i].0,std::mem::take(&mut groups[i]))
        }).collect()
    }
