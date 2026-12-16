    let mut bytes=[0;3];
    let row=engine_k::te_block_ellipsis(style.font.font.0,style.font.size.to_bits(),style.font.features.0,
        style.lang.0,revision,&mut bytes).unwrap();
    assert_eq!(row.stage,3);
    let target=row.target as usize..row.limit as usize;
    exact_layout::ShapeInput{
        paragraph:core::str::from_utf8(&bytes).unwrap().into(),context:target.clone(),target,
        font:FontId(row.font).at_size(f32::from_bits(row.size)),features:FeatureSetId(row.features),
        level:BidiLevel(row.level as u8),script:Script(row.script),lang:Lang(row.lang),metric_revision:row.generation
    }
}

fn wire_glyph(g: Option<&Glyph>) -> engine_k::TeItemizeGlyph {
    match g {
        Some(g)=>engine_k::TeItemizeGlyph{id:g.id,cluster:g.cluster,advance:g.advance.to_bits(),x:g.x_offset.to_bits(),y:g.y_offset.to_bits()},
        None=>engine_k::TeItemizeGlyph{id:0,cluster:0,advance:0,x:0,y:0},
    }
}
