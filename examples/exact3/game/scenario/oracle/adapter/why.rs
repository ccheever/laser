    let mut fields=[0u32;3];
    let tag=scenario_k::sc_why(&look_frame(report,target),&mut fields).unwrap();
    let i=fields[0] as usize;
    if tag==5 {return VisibilityVerdict::AbsentFromReport}
    if tag==1 {
        let item=&report.rejected[i];
        return VisibilityVerdict::RejectedByProducer{producer:item.producer,reason:item.reason}
    }
    let item=&report.seen[i];
    let producer=item.producer;
    let rect=item.placed.rect;
    let depth=item.placed.depth;
    let flags=fields[1];
    let value=f32::from_bits(fields[2]);
    match tag {
        0=>VisibilityVerdict::Visible{producer,rect,depth,area_fraction:value},
        2=>VisibilityVerdict::ZeroExtent{producer,rect},
        3=>VisibilityVerdict::OffScreen{producer,rect,edges:ClipEdges{
            left:flags&1!=0,right:flags&2!=0,top:flags&4!=0,bottom:flags&8!=0}},
        4=>{
            let other=&report.seen[flags as usize];
            VisibilityVerdict::LikelyOccluded{producer,rect,depth,by:other.owner.clone(),
                by_producer:other.producer,depth_delta:value,conservative:true}
        }
        _=>unreachable!(),
    }
