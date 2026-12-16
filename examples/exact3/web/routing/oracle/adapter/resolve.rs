fn resolve_rows(initial:bool,name:&str,text:&[u8],strs:&[u32],rows:&[u32],policies:&[u32])->Option<(usize,Vec<u16>)>{
    let mut size=k::loan_size(256+rows.len()*24,1);
    loop {
        let mut packet=vec![0;size];
        let mut heap=vec![0;k::loan_size(size,12)];
        let mut all=vec![0;size];
        let mut own=vec![0;size];
        let mut result=vec![0;size];
        let n=k::web_routing_resolve(initial as u8,name.as_bytes(),text,strs,rows,policies,
            &mut packet,&mut heap,&mut all,&mut own,&mut result).unwrap();
        match n {
            -1=>size=k::next_size(size).expect("route projection exceeds ABI capacity"),
            0=>return None,
            1.. =>return Some((result[0] as usize,result[1..n as usize].iter().map(|&x|x.try_into().unwrap()).collect())),
            _=>panic!("invalid route projection {n}"),
        }
    }
}

fn route_for(plan:&Plan,initial:bool,name:&str)->Option<(usize,Vec<u16>)>{
    let view=routing_view::view(plan);
    let mut rows=Vec::with_capacity(4*plan.routes.len());
    for r in &plan.routes {
        rows.extend([r.name.0,r.pattern.0,r.notfound as u32,r.render as u32]);
    }
    resolve_rows(initial,name,&view.text,&view.strs,&rows,
        &[RenderPolicy::Request as u32,RenderPolicy::Client as u32])
}

// The unmodified unit test takes a function over an explicit route
// table. It has no Plan. Project its strings into the same view layout.
#[cfg(test)]
fn own_params(table:&exact_route::Table,route:usize)->Vec<u16>{
    let (mut text,mut strs,mut rows)=(String::new(),vec![],vec![]);
    for (i,item) in table.routes.iter().enumerate(){
        let name=i.to_string();
        let id=(strs.len()/2) as u32;
        for s in [name.as_str(),item.pattern.as_str()] {
            strs.extend([text.len() as u32,s.len() as u32]);
            text.push_str(s);
        }
        rows.extend([id,id+1,item.notfound as u32,0]);
    }
    resolve_rows(true,&route.to_string(),text.as_bytes(),&strs,&rows,&[1,2])
        .map(|(_,places)|places).unwrap_or_default()
}
