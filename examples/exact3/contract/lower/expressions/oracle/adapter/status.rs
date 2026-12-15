    let target=match args.first() {Some(Expr::Ident(n,_))=>Some(n),_=>None};
    let (kind,index)=match target.map(|n|scope.lookup(n)) {
        None=>(0,0),
        Some(Some((Ref::Resource(i),_)))=>(1,i),
        Some(Some((Ref::Mutation(i),_)))=>(2,i),
        _=>(3,0),
    };
    let status=cl_ffi::cl_expr_status(name.as_bytes(),u32::try_from(args.len()).unwrap(),kind).unwrap();
    match status>>32 {
        0=>{}
        tag @ (1|2)=>{
            let id=if kind==1 {l.resources[index as usize].0} else {l.mutations[index as usize].0};
            asm.op(Opcode::from_wire(status as u8).unwrap(),&[exact_plan::asm::Arg::Idx(id)]);
            return Ok(if tag==1 {Ty::Bool} else {Ty::Option(Box::new(Ty::Record("Failure".into())))})
        }
        3=>return err("lower-failed",format!("`{name}(x)` names one resource"),span),
        4=>return err("lower-failed",format!("`{}` is not a resource or mutation",target.unwrap()),span),
        5=>return err("lower-pages-status","name one paginated resource",span),
        6=>return err("lower-pages-status","name a paginated resource",span),
        7=>return err("lower-current","`current(x)` names one resource",span),
        8=>return err("lower-current",format!("`{}` is not a resource",target.unwrap()),span),
        9=>return err("lower-pending","`pending(x)` names one resource or mutation",span),
        10=>return err("lower-pending",format!("`{}` is not a resource or a mutation",target.unwrap()),span),
        _=>panic!("invalid checked resource projection"),
    }
