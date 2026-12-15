    use crate::windows_k as k;
    let s=selection;
    let mask=k::flags(&[s.document,s.element,s.proven,s.estimated,s.measured_document,
        s.measured_element,s.pins,s.unpinned,s.reach,s.measured_reach,s.measured_end,s.start,
        s.end,s.scroll,s.fragments,s.patch_items,s.literal_items,s.fragment_children,s.edge_margin,
        s.no_edge_margin,s.lazy,s.recycle,s.no_recycle,s.page_items_indexed.is_some(),
        s.page_items_indexed.unwrap_or(false)]);
    let opts=k::flags(&[development,record_scroll,keep_heights,route_links,baked,retained,
        intersection,scoped,qualified_keys,scoped_ids]);
    let (tag,a,b)=crate::events::reach::pack(s.margin);
    Ok(k::bytes("window",|dst|k::web_window_runtime(mask,opts,tag,a,b,dst).unwrap()))
}
