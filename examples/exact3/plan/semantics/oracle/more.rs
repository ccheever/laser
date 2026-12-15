for n in [1,2,16,17,20] {
    let (mut p,unit,name)=base_plan();
    for _ in 0..n {
        let arm=push_rootless(&mut p,unit);
        p.component_defs.push(ComponentDefsRow{name,arm,props:DerivesRange{start:0,len:0}});
    }
    let frame=ComponentDefFramesRow{def:ComponentDefsId(0),slots:SlotsRange{start:0,len:0},action_props:ActionsRange{start:4,len:2}};
    for i in 1..n {
        p.component_uses.push(ComponentUsesRow{def:ComponentDefsId(i),parent:None,arm:Some(ArmsId(i-1)),order:0,args:ArgsRange{start:0,len:0}});
    }
    validate(&p);
    p.component_def_frames.push(frame);
    validate(&p);
    if n>1 {
        p.component_uses[0].def=ComponentDefsId(0);
        validate(&p);
        p.component_uses[0].def=ComponentDefsId(1);
        p.component_uses[0].args.len=1;
        validate(&p);
        p.component_uses[0].args.len=0;
        p.component_use_frames.push(ComponentUseFramesRow{use_id:ComponentUsesId(0),action_args:ComponentUseActionsRange{start:0,len:1},slot_arm:None});
        validate(&p);
        p.component_use_frames[0].action_args.len=0;
        p.component_slots.push(ComponentSlotsRow{def:ComponentDefsId(0),parent:None,arm:Some(ArmsId(0)),order:0});
        validate(&p);
        if n==2 {
            p.component_defs[1].props=DerivesRange{start:3,len:2};
            for i in [0,1,2,3,4,5,6,u32::MAX] {
                emit(&p,1,i,p.is_component_region(RegionsId(i)) as u64);
                emit(&p,2,i,pair(p.component_action_prop(ActionsId(i))));
                emit(&p,3,i,p.def_frame(ComponentDefsId(i)).map_or(u32::MAX,|_|0) as u64);
                emit(&p,4,i,p.use_frame(ComponentUsesId(i)).map_or(u32::MAX,|_|0) as u64);
                emit(&p,5,i,pair(p.component_prop(i)));
            }
        }
    }
}
{
    let (mut p,unit,name)=base_plan();
    let arm=push_rootless(&mut p,unit);
    let slot=push_rootless(&mut p,unit);
    p.component_defs.push(ComponentDefsRow{name,arm,props:DerivesRange{start:0,len:0}});
    p.component_uses.push(ComponentUsesRow{def:ComponentDefsId(0),parent:None,arm:None,order:0,args:ArgsRange{start:0,len:0}});
    p.component_use_frames.push(ComponentUseFramesRow{use_id:ComponentUsesId(0),action_args:ComponentUseActionsRange{start:0,len:0},slot_arm:Some(slot)});
    p.component_uses.push(ComponentUsesRow{def:ComponentDefsId(0),parent:None,arm:Some(slot),order:0,args:ArgsRange{start:0,len:0}});
    validate(&p);
    emit(&p,1,1,p.is_component_region(RegionsId(1)) as u64);
    p.regions[1].parent=Some(NodesId(0));
    validate(&p);
    p.regions[0].parent=Some(NodesId(0));
    validate(&p);
}
