pub(crate) fn split_action_arg(expr:&Expr)->Option<(&str,&[Expr])>{
    let (kind,name,args)=match expr{
        Expr::Ident(n,_)=>(1,n.as_str(),&[][..]),
        Expr::Call(n,a,_)=>(2,n.as_str(),a.as_slice()),
        _=>(0,"",&[][..])
    };
    let count=cl_ffi::ffi::cl_components_split_action(kind,args.len() as u32).unwrap();
    if count==u32::MAX {None} else {Some((name,&args[..count as usize]))}
}
