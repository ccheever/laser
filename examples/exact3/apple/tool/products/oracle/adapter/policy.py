"""Replace decisions only in the disposable copy. Child implementations stay intact."""
from pathlib import Path

def install(tree):
    path=tree/'apple/tool/src/build.rs'
    text=path.read_text()
    def replace(start,end,body):
        nonlocal text
        first=text.index(start)
        last=text.index(end,first)
        text=text[:first]+body+'\n    '+text[last:]
    replace('pub fn prebuild(', 'pub(crate) use catalogue', '''
use products::k;

fn prepare_job(op:u32) -> Result<()> {
    match op {
        1 | 2 => prepare_catalogue(op==2).map(drop),
        3 => prebuilt::prepare(|_| Ok(())).map(drop),
        _ => unreachable!()
    }
}
pub fn prebuild(simulator:bool) -> Result<()> {
    prepare_job(k::at_prebuild(simulator).unwrap())
}
pub fn prebuild_ibex_carrier(simulator:bool) -> Result<()> {
    let target=catalogue::target(simulator);
    let mut progress=0;
    let mut result=Ok(());
    loop {
        let mut buffer=[0;64];
        let n=k::at_prebuild_ibex_carrier(progress,result.is_err(),&mut buffer).unwrap();
        if n==0 { return result; }
        let (catalogue,piece)=std::str::from_utf8(&buffer[..usize::try_from(n).unwrap()]).unwrap().split_once('/').unwrap();
        result=swift_hooks::optional_feature_session_archive(target,catalogue,piece,false,true).map(drop);
        progress+=1;
    }
}
''')
    replace('pub fn prebuild_resident()', 'include!("build/archive_recipes.rs")','''
pub fn prebuild_resident() -> Result<()> {
    prepare_job(k::at_prebuild_resident().unwrap())
}
''')
    replace('let action = BuildAction::PrepareAndLink(prebuild);','fn build_at(','''
    let request=k::at_build_preparing().unwrap();
    let action=BuildAction::PrepareAndLink(prebuild);
    assert_eq!(request & 15, products::tag(&action));
    assert_ne!(request & 128,0);
    app_product_at(options,(&products::default_app(),source),request&16!=0,request&32!=0,None,action,None)
}
''')
    replace('let compile_only =','let app_dir =','''
    let own_tag = match action {
        BuildAction::LinkOwn(value) | BuildAction::LinkObserved(value) => value as u32,
        _ => u32::MAX,
    };
    #[cfg(test)]
    let seeded=matches!(action,BuildAction::OriginLinkSeed{origin:true,..});
    #[cfg(not(test))]
    let seeded=false;
    let tag=products::tag(&action);
    let policy=k::at_build_at(tag,own_tag,seeded,resident.is_some(),options.reference).unwrap();
    let compile_only=policy&4!=0;
    let qualify_origin=policy&8!=0;
    let unpublished=policy&16!=0;
    let mut own=core_product::Selected::for_build(&action,options.development);
    let probe=match action { BuildAction::LinkOriginProbe(p)=>Some(p), _=>None };
''')
    replace('let app_dir = source','let Options {',"""
    let (app_dir,manifest,app_worlds)=product_inputs::acquire(source)?;
    let launch_link=app_worlds.launch();
    """)
    text=text.replace('mod products;', 'mod products;\nmod product_inputs;')
    text=text.replace('crate::recorded_canvas::check_plan(&compiled.0)','product_inputs::check_plan(&compiled.0)')
    text=text.replace('let compiled = if reference {','let compiled = if policy&32!=0 {')
    replace('let target = match action','let (compiled, selected)', '''
        let target=match policy&3 {
            0=>origin::Target::Standalone(app_dir,compile_only),
            1=>origin::Target::Resident,
            2=>origin::Target::Core,
            _=>unreachable!(),
        };
''')
    text=text.replace('if has_ibex_carrier && origin.is_some() {','''
        let source_policy=k::at_products_source_policy(has_ibex_carrier,origin.is_some(),development,resident.is_some()).unwrap();
        if source_policy==1 {''').replace('if !development && !has_ibex_carrier {','if source_policy==2 {').replace('else if resident.is_none() && !has_ibex_carrier {','else if source_policy==3 {')
    text=text.replace('if has_world && resident.is_some() {','''
        let admission=k::at_products_admission(resident.is_some(),has_world,selected_canvas.is_some(),origin.is_some()).unwrap();
        if admission==1 {''').replace('if selected_canvas.is_none() && !has_world {','if admission&2!=0 {')
    text=text.replace('own.select_app_providers(','''
        let after_canvas=k::at_products_admission(resident.is_some(),has_world,has_canvas,origin.is_some()).unwrap();
        own.select_app_providers(''').replace('resident.is_none() && origin.is_none() && !has_canvas && !has_world,','after_canvas&4!=0,')
    text=text.replace('if !has_canvas && !has_world {','if after_canvas&2!=0 {')
    text=text.replace('if resident.is_none() && !reference {','if after_canvas&8!=0 {')
    replace('let vector_data = (!has_canvas','.then(|| exact_apple_stamp', '''
        let needed=!has_canvas && resident.is_none() && exact_apple_stamp::vectors::needed(&compiled.0);
        let vector_data=k::at_products_bake(has_canvas,resident.is_some(),needed).unwrap()''')
    replace('if !reference && standalone_drawers.is_empty()', 'Some(prebuild(simulator)?)', '''
            if k::at_products_prepare(tag,reference,!standalone_drawers.is_empty(),own.is_some()).unwrap() => {''')
    replace('let archive_root =','let engine =','''
    let archive=|file,gesture| k::at_products_archive(unpublished,own.is_some(),origin.is_some(),
        resident.is_some(),!standalone_drawers.is_empty(),file,gesture,prepared.is_some()).unwrap();
    let (mut file, mut gesture)=(0,0);
    let archive_root=loop {
        match archive(file,gesture) {
            0=>break root().join("target/skelios"),
            1=>file=1+app_dir.join("app.ibc").is_file() as u32,
            2=>gesture=1+compiled.as_ref().is_some_and(|((plan,_),_,_)| swift_hooks::needs_gesture_bridge(plan)) as u32,
            3=>break prepared.unwrap(),
            4=>break catalogue::read(simulator)?,
            _=>unreachable!(),
        }
    };
    let flags=k::at_products_fixtures(app.as_bytes(),simulator,development,resident.is_some()).unwrap();
    let appearance_acceptance=flags&1!=0;
    let accessibility_fixture=flags&2!=0;
    let notes_checks=flags&4!=0;
    let captured_input_checks=flags&8!=0;
    let list_checks=flags&16!=0;''')
    replace('let engine = if origin.is_some()', 'let matrix =','''
    let identity=|id| String::from_utf8(products::bytes(|dst|
        k::at_products_identity(id,simulator,development,origin.is_some(),resident.is_some(),probe.is_some(),
            app.as_bytes(),own.suffix().as_bytes(),resident.map_or("",|r|r.0).as_bytes(),
            probe.map_or("",|p|p.name).as_bytes(),dst).unwrap())).unwrap();
    let name=identity(false);''')
    replace('let matrix =', 'fs::create_dir_all(&out)', '''
    let output=k::at_products_output(tag,resident.is_some(),simulator,reference).unwrap();
    let matrix=(output&4!=0).then(||product_directory("compile-only"));
    let out=match output&3 {
        0=>product_directory(&name),
        1=>resident.unwrap().1.to_path_buf(),
        2=>matrix.as_ref().unwrap().join(&name),
        _=>unreachable!(),
    };
    #[cfg(test)]
    let out=if output&8!=0 {
        let BuildAction::OriginLinkSeed { out, .. }=&action else { unreachable!() };
        out.to_path_buf()
    } else { out };
    let swift_cache_root=matrix.as_deref().unwrap_or(&out);''')
    replace('let sdk_name =','let (triple, minimum_os)', '''
    let sdk_name=if output&16!=0 { "iphonesimulator" } else { "iphoneos" };
    let app_target=(output&32!=0).then_some(&manifest);''')
    replace('let identifier = format!','let executable =','let identifier=identity(true);')
    replace('let navigation_acceptance','let mut has_acceptance','''
    let navigation_acceptance=flags&32!=0;
    let scene_admission_acceptance=flags&64!=0;
    let nested_paging_fixture=flags&128!=0;
    let dialog_access_fixture=flags&256!=0;
    let nav_pop_acceptance=flags&512!=0;
    let native_callback_acceptance=flags&1024!=0;''')
    for expr,bit in [('development && app == "apple-tabs"',2048),('development && app == "apple-fields"',4096),
                     ('development && app == "apple-images"',8192),('development && app.starts_with("apple-vectors")',16384),
                     ('(development || simulator) && app == "apple-alerts"',32768)]:
        text=text.replace(expr,'flags&'+str(bit)+'!=0')
    replace('let launch_transport =','registry += &swift_hooks::launch_hooks(','''
        let launch=k::at_products_launch(transport,resident.is_some(),dynamic_core,!plan.fetches.is_empty(),development).unwrap();
        let launch_transport=launch&1!=0;
        launch_marks=launch&2!=0;''')
    for original,updated in [
        ('app_worlds.keys().next().cloned()', 'app_worlds.first()'),
        ('contact_surfaces: contact_surfaces.clone()', 'contact_surfaces: app_worlds.contacts()'),
        ('app_worlds: &app_worlds,', 'app_worlds: &app_worlds.for_link(),'),
        ('two_contacts: !contact_surfaces.is_empty()', 'two_contacts: app_worlds.has_contacts()')]:
        assert text.count(original)==1, original
        text=text.replace(original,updated)
    replace('vectors = vector_data.is_some();','let ((mut header, mut registry), router)',
        (Path(__file__).parent/'lattice.rs').read_text())
    # The assembly supersedes the separate constructor, capture and worker
    # replacements of session.install; it calls those K functions itself.
    replace('let ((mut header, mut registry), router)','let ordinary_resident',
        (Path(__file__).parent/'assembly.rs').read_text())
    # The staging overlay builds SwiftHooks from K's record in the order of
    # the original literal, so the field list comes from the original.
    import sys
    sys.path.insert(0,str(Path(__file__).parent.parent))
    import staging
    names=staging.fields(text)
    flags=[n for n in names if n not in staging.DATA]
    data={'image_events':'image_events','owner':'owner.take().unwrap()',
          'world_surface':'app_worlds.first()','contact_surfaces':'app_worlds.contacts()',
          'delivery':'delivered.take().unwrap()','auth':'authed.take()'}
    record='swift_hooks::SwiftHooks {\n'+''.join(
        f'                        {n}: {data[n]},\n' if n in data else f'                        {n}: r[{flags.index(n)}] != 0,\n'
        for n in names)+'                        ..Default::default()\n                    }'
    body=(Path(__file__).parent/'staging.rs').read_text()
    assert body.count('/* RECORD */')==1
    replace('let ordinary_resident','swift_link::compile_and_link(',body.replace('/* RECORD */',record))
    path.write_text(text)
