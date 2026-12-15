    use crate::windows_k as k;
    let mask=selection.mask();
    let opts=k::flags(&[development,record_scroll,keep_heights,route_links,baked,retained,
        intersection,scoped,qualified_keys,scoped_ids]);
    let (tag,a,b)=crate::events::reach::pack(selection.margin);
    Ok(k::bytes("window",|dst|k::web_window_runtime(mask,opts,tag,a,b,dst).unwrap()))
}
