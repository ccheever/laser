// A settled derive cannot have an owner. Public validation rejects it
// before component validation can inspect the same derive as a prop.
{
    let (mut p,unit,name)=base_plan();
    let arm=push_rootless(&mut p,unit);
    let other=push_rootless(&mut p,unit);
    p.component_defs.push(ComponentDefsRow{name,arm,props:DerivesRange{start:0,len:1}});
    p.derives.push(DerivesRow{name,ty:TypesId(0),owner:Some(arm),unsettled:false,body:unit});
    (p,unit,name,arm,other)
}
