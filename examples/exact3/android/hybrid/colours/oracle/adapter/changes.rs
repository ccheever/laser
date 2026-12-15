    let mut out=Vec::new();
    let mut paint_changed=HashSet::new();
    let mut change=|id,kind|{
        let action=k::ah_colour_change(kind,node_uses_accent_text(snap,id)).unwrap();
        if action&1!=0{state.remove_accent_text(id);}
        if action&2!=0{
            let mut chain=Vec::new();
            fill_ancestor_chain(snap,id,&mut chain);
            state.set_accent_text(id,chain);
        }
        if action&4!=0{paint_changed.insert(id);}
        if action&8!=0{out.push(id);}
    };
    for r in &rev.removals{
        for (i,t) in [Table::Node,Table::ColourRoles,Table::ImageStyle,Table::Paint,Table::Material].into_iter().enumerate(){
            if r.table==t as u32{change(r.key as u32,i as u32);}
        }
    }
    for r in &rev.colour_roles{change(r.node,5);}
    for r in &rev.imagery{change(r.node,6);}
