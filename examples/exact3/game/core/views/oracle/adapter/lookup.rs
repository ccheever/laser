        let mut rest=name;
        let mut scan=crate::kv::GcViewsScan::default();
        for page in &self.view.anchors {
            let (part,tail)=rest.split_at(rest.floor_char_boundary(ANCHOR_BYTES));
            match crate::kv::gc_views_page_find(&mut scan,page.state,&page.table,&page.names,
                part.as_bytes(),!tail.is_empty()).unwrap() {
                0=>rest=name,
                1=>rest=tail,
                hit=>{
                    let row=page.table[(hit-2) as usize];
                    return Some(Rect{x:f32::from_bits(row.x),y:f32::from_bits(row.y),
                        width:f32::from_bits(row.width),height:f32::from_bits(row.height)});
                }
            }
        }
        None
