fn load_hook(def:Option<&Migrations>)->crate::ks::GcLoadHook {
    let Some(m)=def else {return Default::default()};
    crate::ks::GcLoadHook {
        installed:true,logic:m.current.logic,content:m.current.content,
        invalid:m.invalid.is_some(),invalid_chain:m.invalid_chain.is_some(),fault:u32::from(m.fault)
    }
}

fn registered_target(res:&crate::registry::ResourceEntry)->Shape {
    let current=(res.shape)();
    let body=super::resource_body(res,&current);
    if body==0 {return current}
    let mut dst=[0;19];
    let mut short=[0;5];
    let size=crate::ks::gc_saves_registered_shape(body,res.id,&mut dst,&mut short).unwrap();
    assert!((1..=19).contains(&size));
    #[cfg(not(all(target_arch="wasm32",not(debug_assertions))))]
    if res.short.as_bytes()!=&short[..res.short.len().min(short.len())] {return current}
    let mut r=Reader::new(&dst[..size as usize]);
    let mut target=Shape::decode(&mut r).unwrap();
    r.finish().unwrap();
    if let (Shape::Record(source),Shape::Record(dest))=(&current,&mut target) {
        dest.name=source.name;
        for (f,item) in dest.fields.iter_mut().zip(&source.fields) {f.name=item.name;}
    }
    target
}

#[allow(clippy::too_many_arguments)]
pub(super) fn migrated_load(
    bytes:&[u8],calls:Calls,schema:Rc<Schema>,fault:Option<Fault>,
    hier:Option<crate::HierFault>,source:Option<&crate::Content>,
    report:Option<(u32,&mut LoadReport)>
)->Result<Sim,LoadError> {
    let definition=schema.registration.load_hook.as_ref().map(|m|m.definition());
    let hook=load_hook(definition);
    let paths=definition.map(path_ids).unwrap_or_default();
    let mode=report.as_ref().map_or(0,|r|r.0);
    let request=crate::ks::gc_saves_select(&hook,&paths,&bytes[..bytes.len().min(28)],mode).unwrap();
    let migrated=match request.stage {
        0=>return Err(match request.code {
            1=>LoadError::NotASave,
            2=>LoadError::Version{saved:u32::from_le_bytes(bytes[8..12].try_into().unwrap())},
            3=>DecodeError::End{at:request.at as usize}.into(),
            _=>unreachable!("checked registration"),
        }),
        1=>{
            let mut plain=LoadReport::default();
            let output=report.map_or(&mut plain,|r|r.1);
            let steps=request.path.checked_sub(1).map_or(&[][..],|i|definition.unwrap().paths[i as usize].1.as_slice());
            let run=if request.report {prepare::<true>} else {prepare::<false>};
            Some(run(bytes,&schema,calls,steps,output,request.fault as u8,&hook,&request)?)
        }
        2=>None,
        _=>unreachable!(),
    };
    Sim::load_ready(migrated.as_deref().unwrap_or(bytes),calls,schema,fault,hier,source,request.continued)
}
