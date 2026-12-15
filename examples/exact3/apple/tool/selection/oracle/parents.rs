fn parent_record(p: &Plan) {
    let v = views::project(p);
    println!("{}",json!({"parents":views::sites(p), "nodes":hex(&v.nodes), "bindings":hex(&v.bindings),
        "derives":v.derives, "code":hex(&p.code), "spans":hex(&v.spans), "text":hex(&v.text),
        "router":p.router.is_some(), "inline":selection::inline_paragraphs(p),
        "hidden":accessibility_hidden(p), "alerts":selection::alerts(p),
        "prompt":prompt_fields(p), "search":header_search(p),"pinned":selection::pinned_headers(p)}));
}

fn parent_cases(bound: &Plan) {
    use exact_plan::{NodesId, SlotsId, ComponentUsesRow, ComponentSlotsRow, ComponentDefsId, ArgsRange};
    include!("at_parent_inputs.in");
    let mut p=bound.clone();
    let mut node=bound.nodes.get(0).unwrap();
    node.parent=None;
    node.arm=None;
    node.node_type=NodeType::Text as u8;
    node.bindings.start=1;
    node.bindings.len=1;
    let mut child=node;
    child.node_type=NodeType::TextInput as u8;
    child.bindings.start=2;
    child.parent=Some(NodesId(0));
    let mut b=p.bindings.get(0).unwrap();
    b.kind=BindingKind::Prop;
    b.id=31;
    let mut pad=b;
    pad.id=0;
    *p.nodes.to_mut()=vec![node];
    *p.bindings.to_mut()=vec![pad,b,pad];
    parent_record(&p);
    for which in 0..2 {
        for parent in [None,Some(NodesId(0))] {
            if which==0 {
                p.component_uses.push(ComponentUsesRow{def:ComponentDefsId(0),parent,arm:None,
                                                       order:0,args:ArgsRange{start:0,len:0}});
            } else {
                p.component_slots.push(ComponentSlotsRow{def:ComponentDefsId(0),parent,arm:None,order:0});
            }
            parent_record(&p);
        }
        p.component_uses.clear();
        p.component_slots.clear();
    }
    let mut nontext=node;
    nontext.node_type=0;
    nontext.bindings.start=0;
    nontext.bindings.len=1;
    // An unrelated first edge cannot substitute for the second parent.
    *p.nodes.to_mut()=vec![nontext,node];
    for parent in [None,Some(NodesId(1))] {
        p.regions.push(exact_plan::RegionsRow{parent,kind:exact_plan::RegionKind::When,
            arm:None,order:0,subject:b.expr,key:b.expr,arms:exact_plan::ArmsRange{start:0,len:0}});
    }
    parent_record(&p);
    p.regions.clear();
    for parent in [None,Some(NodesId(1))] {
        p.component_uses.push(ComponentUsesRow{def:ComponentDefsId(0),parent,arm:None,
                                                order:0,args:ArgsRange{start:0,len:0}});
    }
    parent_record(&p);
    p.component_uses.clear();
    for parent in [None,Some(NodesId(1))] {
        p.component_slots.push(ComponentSlotsRow{def:ComponentDefsId(0),parent,arm:None,order:0});
    }
    parent_record(&p);
    p.component_slots.clear();
    let mut wide=node;
    wide.bindings.start=0;
    wide.bindings.len=12;
    let mut leaf=child;
    leaf.node_type=0;
    leaf.bindings.start=12;
    *p.nodes.to_mut()=vec![wide,leaf];
    *p.bindings.to_mut()=vec![pad;13];
    p.bindings.to_mut()[12]=b;
    parent_record(&p);
    p.bindings.to_mut()[12].id=45;
    parent_record(&p);
    *p.bindings.to_mut()=vec![pad,b,pad];
    for parent in [node,nontext] {
        *p.nodes.to_mut()=vec![parent,child];
        parent_record(&p);
    }
    let mut expr=vec![];
    for value in ["alertdialog","ALERTDIALOG","alert","dialog","some\tdialog","header","Header","search","Search","text","n/a"] {
        let id=p.strings.len() as u32;
        p.strings.push(value);
        let start=p.code.len() as u32;
        p.code.to_mut().push(2);
        p.code.to_mut().extend(id.to_le_bytes());
        p.code.to_mut().push(40);
        expr.push(exact_plan::Code{offset:start,len:6});
    }
    expr.push(exact_plan::Code{offset:p.code.len() as u32,len:1});
    p.code.to_mut().push(255);
    p.router=Some(SlotsId(0));
    for (prop,ids) in [(21,vec![0,1,2,3,11]),(33,vec![0,3,4,5,6,11]),(15,vec![7,8,9,11])] {
        for id in ids {
            for kind in [BindingKind::Prop,BindingKind::Style] {
                let test=exact_plan::BindingsRow{kind,id:prop,expr:expr[id],..b};
                let tag=exact_plan::BindingsRow{id:33,expr:expr[5],..b};
                let ty=exact_plan::BindingsRow{id:15,expr:expr[7],..b};
                *p.nodes.to_mut()=vec![node,child];
                *p.bindings.to_mut()=if prop==15 {vec![pad,tag,test]} else {vec![pad,test,ty]};
                parent_record(&p);
                p.nodes.to_mut()[0].bindings.start=0;
                p.bindings.to_mut()[2]=test;
                parent_record(&p);
            }
        }
    }
    for id in [20,22,30,31,32,34,44,45,46,47,68,69,70] {
        for kind in [BindingKind::Prop,BindingKind::Style] {
            *p.nodes.to_mut()=vec![node,child];
            *p.bindings.to_mut()=vec![pad,exact_plan::BindingsRow{kind,id,expr:expr[11],..b},pad];
            parent_record(&p);
        }
    }
    // Two overrides exercise final semantic tags and any authored
    // position. Keep an unreferenced leading binding in every plan.
    for value in ["section","sticky","Sticky","relative"] {
        let id=p.strings.len() as u32;
        p.strings.push(value);
        let offset=p.code.len() as u32;
        p.code.to_mut().push(2);
        p.code.to_mut().extend(id.to_le_bytes());
        p.code.to_mut().push(40);
        expr.push(exact_plan::Code{offset,len:6});
    }
    let mut list=nontext;
    list.node_type=NodeType::List as u8;
    let mut section=node;
    section.node_type=0;
    section.parent=Some(NodesId(0));
    let mut header=section;
    header.parent=Some(NodesId(1));
    header.bindings.start=2;
    header.bindings.len=4;
    let tag=|i:usize|exact_plan::BindingsRow{id:33,expr:expr[i],..b};
    let pos=|i:usize|exact_plan::BindingsRow{kind:BindingKind::Style,id:23,expr:expr[i],..b};
    for (first,last) in [(5,5),(6,5),(5,6),(5,11)] {
        for (x,y) in [(13,15),(15,13),(14,15),(11,15)] {
            *p.nodes.to_mut()=vec![list,section,header];
            *p.bindings.to_mut()=vec![pad,tag(12),tag(first),pos(x),tag(last),pos(y)];
            parent_record(&p);
        }
    }
    *p.bindings.to_mut()=vec![pad,tag(12),tag(5),pad,pad,pos(13)];
    for id in [22,23,24] {
        for kind in [BindingKind::Prop,BindingKind::Style] {
            p.bindings.to_mut()[5]=exact_plan::BindingsRow{id,kind,..pos(13)};
            parent_record(&p);
        }
    }
    p.bindings.to_mut()[5]=pos(13);
    for at in [1,2] {
        for (kind,id) in [(BindingKind::Style,33),(BindingKind::Prop,32),(BindingKind::Prop,34)] {
            let saved=p.bindings.get(at).unwrap();
            p.bindings.to_mut()[at]=exact_plan::BindingsRow{kind,id,..saved};
            parent_record(&p);
            p.bindings.to_mut()[at]=saved;
        }
    }
    p.nodes.to_mut()[0].node_type=0;
    parent_record(&p);
    *p.nodes.to_mut()=vec![];
    *p.bindings.to_mut()=vec![];
    parent_record(&p);
}
