    use snapshot::k::{AppleProbe,AppleSpan};
    let scene=&held.scene;
    let h=&scene.header;
    let header=[h.session,h.revision,h.base,h.tables,h.schema.into(),h.generation.into(),h.whole.into(),h.roots.into()];
    let mut text=Vec::new();
    let mut lend=|s:&str| {
        let span=AppleSpan{start:text.len().try_into().unwrap(),len:s.len().try_into().unwrap()};
        text.extend_from_slice(s.as_bytes());
        span
    };
    let probes:Vec<_>=held.shot.rows[8..].chunks_exact(8).map(|row| {
        let id=row[0];
        let n=&scene.item(id).unwrap().node;
        let label=scene.row::<exact_scene::Label>(id);
        let body=scene.row::<exact_scene::Text>(id);
        let role=scene.role(id).unwrap();
        let cat=&held.shot.catalogue;
        let (rank,isolated)=scene.row::<exact_scene::PaintOrder>(id)
            .map_or((0,0),|v|(v.0.rank,v.0.isolated));
        let tier=snapshot::k::apple_snapshot_uikit(&cat.cols,&cat.keys,&cat.names,id,
            n.kind,exact_scene::Kind::Canvas as u32,n.flags,rank,isolated).unwrap();
        let c=scene.row::<exact_scene::ClipRect>(id);
        let clip=c.map(|v|v.0).unwrap_or_default();
        let sl=scene.row::<exact_scene::Slop>(id).map(|v|v.0).unwrap_or_default();
        #[cfg(exact_native)]
        let interactive=scene.row::<exact_scene::Effect>(id).map_or(1,|v|v.0.interactive as u32);
        #[cfg(not(exact_native))]
        let interactive=1;
        AppleProbe {
            kind:n.kind,first:n.children_offset,count:n.children_count,
            has_label:label.is_some() as u32,has_text:body.is_some() as u32,
            label:lend(label.map_or("",|v|v.1.as_str())),text:lend(body.map_or("",|v|v.1.as_str())),
            role:lend(role.name()),tier:lend(exact_scene::Tier::of(tier).unwrap().name()),
            content:role.from_content() as u32,
            rank,
            interactive,clipped:c.is_some() as u32,x:clip.x.to_bits(),y:clip.y.to_bits(),
            width:clip.width.to_bits(),height:clip.height.to_bits(),
            left:sl.left.to_bits(),top:sl.top.to_bits(),right:sl.right.to_bits(),bottom:sl.bottom.to_bits(),
        }
    }).collect();
