                nodes.push((id,kind));
            }
        }
        let ids=workspace.identifiers().cloned().collect::<Vec<_>>();
        let names=nodes.iter().map(|pair|pair.0.to_owned()).collect::<Vec<_>>();
        let mut offsets=vec![0];
        let mut types=Vec::new();
        let mut kinds=Vec::new();
        for &(_, (kind,ty)) in &nodes {
            kinds.push(match kind {
                Some(NodeType::View)=>1, Some(NodeType::Control)=>2,
                Some(NodeType::ScrollView)=>3, Some(NodeType::TextInput)=>4, _=>0
            });
            types.extend_from_slice(ty.unwrap_or_default().as_bytes());
            offsets.push(types.len().try_into().unwrap());
        }
        let mut matches=vec![0;ids.len()];
        let reply=crate::adapter::k::mac_workspace_plan(&crate::adapter::pack(&ids),
            &crate::adapter::pack(&names),&kinds,&types,&offsets,workspace.panes.len().try_into().unwrap(),
            workspace.dividers.len().try_into().unwrap(),&mut matches).unwrap();
        if reply==0 {return Ok(())}
        assert_ne!(reply,u64::MAX);
        let index=(reply as u32-1) as usize;
        let id=&ids[index];
        match reply>>32 {
            5=>Err(format!("host.macos.workspace testId {id:?} occurs more than once")),
            6=>Err(format!("host.macos.workspace references missing literal testId {id:?}")),
            error=>{
                let (_, (kind,ty))=nodes[matches[index] as usize];
                let description=["","pane","range input","scroll","text field"][error as usize];
                Err(format!("host.macos.workspace testId {id:?} requires a {description}, found {kind:?} {ty:?}"))
            }
        }
