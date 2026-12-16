        let packet=proposal_input(decl,&under,&tuples,&base_of,&changed,&|c|want(c).map(|(v,_)|v));
        let input=refs::tape(&packet);
        let mut work=vec![0;5*(decl.whens.len()+1)+2*tuples.len()+1];
        let result=refs::receive(|dst|laser_forma::forma_export_proposals(&input,&mut work,dst).unwrap());
        let mut commands=crate::View(&result);
        let mut token_ops=Vec::new();
        let mut why=None;
        let mut narrow=Vec::new();
        while !commands.0.is_empty(){
            match commands.word(){
                1=>{
                    let id=commands.word() as usize;
                    let when=id.checked_sub(1).map_or_else(Vec::new,|i|decl.whens[i].conds.clone());
                    token_ops.push(Op::SetToken{name:written.clone(),when,value:commands.text(),at:None,comment:None})
                },
                2=>narrow.push(&tuples[commands.word() as usize].0),
                3=>{
                    why=Some((commands.text(),String::from_utf8(commands.0.to_owned()).unwrap()));
                    break
                }
                _=>unreachable!()
            }
        }
