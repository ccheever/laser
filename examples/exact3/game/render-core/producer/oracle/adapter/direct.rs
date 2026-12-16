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
{
    // A slot without a look leaves a hole. Unknown looks are placements.
    let mut table=k::rc_slots_new(72).unwrap();
    let mut rows=[k::RcSlotRoute::default();2];
    for i in 0..3 {
        let header=k::rc_registration_new(72,i).unwrap();
        if i!=1 {
            assert_eq!(k::rc_slot_bind(&mut table,&mut rows,header,8-i as u64).unwrap(),1<<32);
        }
        assert!(k::rc_slot_commit(&mut table,header).unwrap());
    }
    let mut cursor=k::RcLoanCursor::default();
    let mut routes=[0;4];
    for look in [6,7,8,6] {
        let p=u32::try_from(k::rc_slot_find(&table,&rows,look).unwrap()).ok();
        let extent=k::rc_row_extent(p.is_some(),p.unwrap_or_default(),cursor.buckets).unwrap();
        assert!(k::rc_loan_push(&mut cursor,&mut routes,extent,p.unwrap_or_default()).unwrap());
    }
    assert_eq!((cursor.used,cursor.buckets,routes),(4,3,[2,1<<32,0,2]));
    let mut spans=[k::RcSpan::default();3];
    let mut order=[0;4];
    assert_eq!(k::rc_rows_push(&routes,&mut spans,&mut order).unwrap(),3);
    assert_eq!(order,[2,0,3,1]);
    assert_eq!(k::rc_loan_group(&spans,1).unwrap().count,0);
}
{
    let mut table=k::rc_slots_new(0x100000001).unwrap();
    let header=k::rc_registration_new(table.renderer,0).unwrap();
    assert!(k::rc_slot_commit(&mut table,header).unwrap());
    let lease=k::rc_adding_new(table.slots.try_into().unwrap(),table.renderer).unwrap();
    assert_eq!((lease.session,lease.epoch),(1,table.renderer));
    assert_eq!(k::rc_adding_capabilities(lease,table.renderer,0x8101).unwrap(),0x8101);
    assert_eq!(k::rc_adding_add(lease,table.renderer,table.slots,false).unwrap(),1);
    assert_eq!(k::rc_adding_add(lease,table.renderer,table.slots,true).unwrap(),1<<32);
    let header=k::rc_registration_new(table.renderer,1).unwrap();
    assert!(k::rc_slot_commit(&mut table,header).unwrap());
    assert_eq!(k::rc_adding_add(lease,table.renderer,table.slots,false).unwrap(),1<<32);
}
{
    let mut tail=k::rc_writer_new(0,0).unwrap();
    assert_eq!((tail.count,tail.length,tail.written),(0,0,0));
    tail.written=31;
    assert_eq!(k::rc_writer_buffer(&mut tail,1,352,0).unwrap(),0);
    assert_eq!(k::rc_writer_buffer(&mut tail,1,351,352).unwrap(),1<<32);
    assert_eq!((tail.count,tail.length,tail.written),(0,0,31));
    assert_eq!(k::rc_writer_buffer(&mut tail,1,352,352).unwrap(),0);
    assert_eq!((tail.count,tail.length,tail.written),(1,352,383));
    assert_eq!(k::rc_writer_buffer(&mut tail,1,704,336).unwrap(),1<<32);
    assert_eq!((tail.count,tail.length,tail.written),(1,352,383));
}
}
