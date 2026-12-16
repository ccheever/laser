    let gate=crate::mutation::resource_gate(&gates,&initial);
    let pages=!plan.resource_pages.is_empty();
    let reads_page=pages && crate::active::walk(plan, crate::active::resource_inputs(plan,row).collect())
        .iter().any(|step|super::reads_page(plan,step));
    let mut dst=vec![0;(initial.len()+encoded_args.len()+gate.len()+decode.len()+source_name.len()*12+256).min(u32::MAX as usize)];
    let n=k::web_data_resource_row(source_name.as_bytes(),initial.as_bytes(),encoded_args.as_bytes(),gate.as_bytes(),
        decode.as_bytes(),crate::modules::resource(plan,row),page_calls(plan),pages,reads_page,&mut dst).unwrap();
    Ok(finish(dst,n))
}
