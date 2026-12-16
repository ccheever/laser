{
// Extra binding probes for hooks that the ordinary renderer workloads omit.
{
    let mut p=k::rc_pipeline_new(0,13,27,0).unwrap();
    assert!(k::rc_pipeline_bias(&mut p,-7,0x80000000).unwrap());
    assert_eq!((p.bias_constant,p.bias_slope),(-7,0x80000000));
    let mut h=k::rc_pass_hooks().unwrap();
    for (lit,expected) in [(false,3),(true,4)] {
        k::rc_post_install(&mut h,lit,false).unwrap();
        assert_eq!(k::rc_post_multi(&mut h).unwrap(),expected);
        assert_eq!(h.post,expected);
    }
    assert!(k::rc_ordered_change_pair(false,false).unwrap());
    assert!(!k::rc_ordered_change_pair(true,false).unwrap());
    assert_eq!(k::rc_changes_restart(false,true,true,true,true).unwrap(),4);
    assert_eq!(k::rc_changes_of(5,5,true).unwrap(),2);
    assert_eq!(k::rc_records_release(true,7,true).unwrap(),2);
    assert!(!k::rc_records_poses(0).unwrap());
    assert!(!k::rc_records_payloads(1,0).unwrap());
}
{
    let mut row=k::RcDrawSubscription::default();
    assert!(k::rc_draw_subscribe(&mut row,true,0).unwrap());
    assert!(k::rc_draw_subscribe(&mut row,false,99).unwrap());
    assert_eq!((row.counted,row.count,row.told,row.install),(1,0,1,1));
}
{
    let mut book=k::RcSceneBook::default();
    let mut pairs=[k::RcScenePair::default();2];
    assert!(k::rc_scene_append(&mut book,&mut pairs,0,1).unwrap());
    assert_eq!(k::rc_scene_linear(book,&pairs,0).unwrap(),1);
    assert_eq!(k::rc_scene_linear(book,&pairs,1).unwrap(),1u64<<32);
    assert_eq!(k::rc_next_mip(9).unwrap(),4);
}
{
    let mut row=k::RcPixelDeclaration::default();
    assert!(k::rc_producer_pixel(&mut row,2,9,true,false,3,8).unwrap());
    assert_eq!((row.integer_scale,row.snapping,row.binding,row.bytes),(1,0,3,8));
    let p=k::rc_producer_upload(3,8,4,1,true).unwrap();
    assert_eq!((p.image.binding,p.mips),(3,1));
    let a=k::rc_array_measure(3,8,1,false).unwrap();
    assert_eq!((a.end_level,a.pixels,a.stride),(0,24,4));
}
{
    let mut cur=k::RcLoanCursor::default();
    let mut routes=[9u64;2];
    assert!(k::rc_loan_push(&mut cur,&mut routes,1,0).unwrap());
    assert_eq!((cur.used,cur.buckets,routes[0]),(1,1,0));
    let mut span=k::rc_loan_group(&[k::RcSpan{first:5,count:2}],0).unwrap();
    assert!(k::rc_loan_shrink(&mut span,1).unwrap());
    assert_eq!((span.first,span.count),(5,1));
}
{
    let id=k::RcPayloadId{index:3,len:2,renderer:9,owner:1,generation:5};
    assert!(k::rc_sync_payload(&id,k::RcPayloadLease{generation:5,length:2}).unwrap());
    assert_eq!(k::rc_sync_users(&[2,7,3]).unwrap(),12);
    let g=k::RcGeometryId{index:4,owner:1,renderer:9};
    assert_eq!(k::rc_sync_geometry(g,9,1,false).unwrap(),4);
}
{
    let mut hooks=k::rc_pass_hooks().unwrap();
    assert_eq!(k::rc_post_install(&mut hooks,true,true).unwrap(),4);
    assert_eq!(k::rc_post_actions(hooks).unwrap(),7);
    assert_eq!(k::rc_layer_install(&mut hooks,true).unwrap(),2);
    assert_eq!(k::rc_layer_install(&mut hooks,false).unwrap(),2);
    assert_eq!(hooks.layers,2);
}
{
    let mut shape=k::rc_geometry_shape(7,true,3).unwrap();
    assert_eq!(shape.elements,3);
    let issuer=k::RcRegistrar{producer:11,epoch:1<<42};
    let id=k::rc_geometry_issue(&mut shape,issuer,9).unwrap();
    assert_eq!((id.index,id.owner,id.renderer),(9,11,1<<42));
    assert_eq!((shape.vertices,shape.indices,shape.elements),(9,9,3));
}
}
