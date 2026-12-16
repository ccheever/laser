            let label=sides.labels.get(&u64::from(node)).map_or("",|(_,s)|s.as_str());
            let value=fields.text.as_deref().unwrap_or("");
            let mut dst=vec![0u8;33+menu_placement.len()+key_shortcuts.len()+label.len()+value.len()];
            let len=ce_bindings::ce_projection_command(menu_placement.as_bytes(),key_shortcuts.as_bytes(),
                label.as_bytes(),value.as_bytes(),&mut dst).unwrap();
            if len==u32::MAX {return Err("projection menu capacity".into());}
            if len!=0 {
                dst.truncate(len as usize);
                let spec=String::from_utf8(dst).unwrap();
                let flags=ce_bindings::ce_projection_menu(item.flags,state.0).unwrap();
