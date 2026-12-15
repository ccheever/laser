        let derive=component.derives.iter().find(|d|Some(d.name.as_str())==name);
        let a=[prop as u32,live as u32,derive.is_some() as u32,resource as u32,
            written_path(list).is_some() as u32,(written_path(key)==Some(var)) as u32,body.len() as u32,
            body.first().is_some_and(|n|n.span()==node_span) as u32,(file==node_file) as u32];
        let request=crate::shapes_bridge::emit(48,&a,&[derive.map_or("",|d|d.name.as_str())]);
        let node=match request.as_str(){
            "D"=>&body[0],
            "L"=>live_row(body,var)?,
            _=>return Err(request[1..].to_owned())
        };
        let mut facts=[3,0,0,a[8],(node.span()==node_span) as u32,0,(request=="L") as u32];
        match node {
            Node::Element{tag,positional,children,..}=>{
                facts[0]=0;
                facts[1]=children.len() as u32;
                facts[2]=(tag=="text") as u32;
                facts[5]=(positional.first().and_then(written_path)==Some(var)) as u32;
            }
            Node::When{..}=>facts[0]=1,
            Node::Match{..}=>facts[0]=2,
            _=>()
        }
        let result=crate::shapes_bridge::emit(49,&facts,&[]);
        if let Some(reason)=result.strip_prefix('E'){Err(reason.to_owned())}else{Ok(result=="L")}
