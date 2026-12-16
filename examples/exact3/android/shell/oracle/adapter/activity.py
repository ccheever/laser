"""JNI handles stay in their owning frames while K selects operations."""
def patch(src, adapter, replace):
    path=src/'android/status.rs'
    path.write_text(path.read_text().split('pub(crate) fn report_to')[0]+(adapter/'status.rs').read_text())
    path=src/'android/view_reports.rs'
    s=path.read_text().replace('use jni::strings::JNIStr;','')
    s=replace(s,'    let reason = match surface.changed','pub(crate) fn insets', '''    match ash::ash_view_step(false,0,true).unwrap() {
        18=>{},
        _=>unreachable!()
    }
    let code = match surface.changed(holder, width, height, density, at_ns) {
        Ok(()) => 0,
        Err(ExtentRefusal::Negative) => 1,
        Err(ExtentRefusal::UnsupportedExtent) => 2,
        Err(ExtentRefusal::Projection) => 3,
    };
    reply(env, false, code)
}

''')
    s=replace(s,'    let sides = [','#[cfg(all(test,', '''    let sides = read_sides(env, [status, navigation, caption, cutout])?;
    let code = match surface.insets(sides, density, at_ns) {
        Ok(()) => 0,
        Err(InsetRefusal::Negative) => 1,
        Err(InsetRefusal::Projection) => 3,
    };
    reply(env, true, code)
}

'''+(adapter/'reports.rs').read_text()+'\n')
    path.write_text(s)
    path=src/'android.rs'
    s=replace(path.read_text(),'    if activity_ok || world_ok {','\n}', '    ash::ash_android_load(activity_ok,world_ok).unwrap()')
    s=replace(s,'            activity.posts.close();','        });', '''            let mut retain=false;
            for step in 0.. {
                match ash::ash_close(step,retain).unwrap() {
                    1=>activity.posts.close(),
                    2=>activity.surface.main.$handler($edge,wall,input),
                    3=>drop(activity.thermal.take()),
                    4=>retain=activity.surface.retains_handle(false),
                    5=>return Ok(Box::into_raw(activity) as jlong),
                    0=>return Ok(0),
                    _=>unreachable!()
                }
            }
            unreachable!()
''')
    s=s.replace('1=>activity.posts.close(),','1=>{activity.posts.close();},').replace('2=>activity.surface.main.$handler($edge,wall,input),','2=>{activity.surface.main.$handler($edge,wall,input);},')
    s=s.replace('if activity.thermal.is_some() {','if ash::ash_event_object(true,activity.thermal.is_some()).unwrap()==1 {')
    s=s.replace('(!game.is_null()).then(', '(ash::ash_event_object(true,!game.is_null()).unwrap()==1).then(')
    path.write_text(s)
    path=src/'android/world_surface.rs'
    s=replace(path.read_text(),'        if handle == 0 {','        let activity = unsafe { &*', '''        let refusal=ash::ash_world_post(handle,!text.is_null()).unwrap();
        if refusal!=0 {return Ok(refusal)}
''')
    s=replace(s,'        let cap = kinds','        if cap == 0 {','''        let cap=ash::ash_world_limit(kinds.len(env)? as u64,
            intensities.len(env)? as u64,sharpnesses.len(env)? as u64).unwrap() as usize;
''')
    s=replace(s,'        if handle == 0 || kinds.is_null()', '        let cap=', """        let request=|step,n| ash::ash_haptics(handle,!kinds.is_null(),!intensities.is_null(),!sharpnesses.is_null(),step,n).unwrap();
        if request(0,0)!=1 {return Ok(0)}
""")
    s=s.replace('if cap == 0 {','if request(1,cap as u32)!=2 {').replace('if n == 0 {','if request(2,n as u32)!=3 {')
    for weak in ['host','host_shape','host_rast']:
        old='let Some(host) = '+weak+'.upgrade_local(env)? else {'
        s=s.replace(old,'let maybe='+weak+'.upgrade_local(env)?; let host=if ash::ash_event_object(true,maybe.is_some()).unwrap()==1 {maybe.unwrap()} else {')
    s=s.replace('if obj.is_null() {','if ash::ash_event_object(true,!obj.is_null()).unwrap()==0 {')
    path.write_text(s.replace('handle == 0 || event.is_null()', '!ash::ash_world_event(handle,!event.is_null()).unwrap()'))
    path=src/'android/events.rs'
    s=path.read_text().replace('struct Event(NonNull<AInputEvent>);','struct Event(NonNull<AInputEvent>, [u32;1]);')
    s=s.replace('match ash::ash_event_object(false,ptr.is_some()).unwrap() {','''let mut held=[0];
            match ash::ash_event_loan(&mut held,1,ptr.is_some()).unwrap() {''').replace('1=>Ok(Self(ptr.unwrap())),','2=>Ok(Self(ptr.unwrap(),held)),').replace('2=>Err(Error::NullPtr(source)),','3=>Err(Error::NullPtr(source)),')
    s=s.replace('unsafe { AInputEvent_release(self.0.as_ptr()) };','if ash::ash_event_loan(&mut self.1,2,false).unwrap()==4 {unsafe { AInputEvent_release(self.0.as_ptr()) };}')
    s=s.replace("fn new(raw: *const AInputEvent, source: &'static str) -> Result<Self> {", """fn acquire(source: &'static str, get: impl FnOnce() -> *const AInputEvent) -> Result<Self> {
            let mut held=[0];
            assert_eq!(ash::ash_event_loan(&mut held,0,false).unwrap(),1);
            let raw=get();""").replace('let mut held=[0];\n            match ash::ash_event_loan','match ash::ash_event_loan')
    for name in ['AMotionEvent_fromJava','AKeyEvent_fromJava']:
        old='let raw = unsafe { '+name+'(env.get_raw().cast(), java.as_raw().cast()) };\n        let event = Event::new(raw, "'+name+'")?;'
        assert s.count(old)==2
        s=s.replace(old,'let event = Event::acquire("'+name+'", || unsafe { '+name+'(env.get_raw().cast(), java.as_raw().cast()) })?;')
    path.write_text(s)
    path=src/'crossing/diagnostics.rs'
    s=replace(path.read_text(),'                let mut blocked =','            })\n            .ok()?', '''                let mut request=ash::ash_sink(0,true).unwrap();
                let mut pending=None;
                loop {
                    request=match request {
                        0=>return,
                        1=>{
                            let mut blocked=SigSet::empty();
                            blocked.add(Signal::SIGPIPE);
                            ash::ash_sink(1,blocked.thread_block().is_ok()).unwrap()
                        }
                        2=>{pending=receive.recv().ok();ash::ash_sink(2,pending.is_some()).unwrap()}
                        3=>{write(pending.take().unwrap());ash::ash_sink(3,true).unwrap()}
                        _=>unreachable!()
                    }
                }
''')
    s=s.replace('.open(format!("/proc/self/fd/{}", pipe.as_raw_fd()))', '''.open({
            let mut path=[0u8;25];
            let n=ash::ash_proc_fd(pipe.as_raw_fd() as u32,&mut path).unwrap();
            std::str::from_utf8(&path[..n as usize]).unwrap().to_owned()
        })''')
    path.write_text(s)
    path=src/'android/thermal.rs'
    s=replace(path.read_text(),'                    if status.is_err() {','                    report(status);','''                    let mut live=None;
                    let mut request=ash::ash_failed_frame(0,status.is_err(),false).unwrap();
                    loop {
                        match request {
                            1=>{live=main.upgrade();request=ash::ash_failed_frame(1,true,live.is_some()).unwrap();}
                            2=>{
                                let (wall,input)=clock.stamps();
                                MainHandle(live.take().unwrap()).background_lifecycle(Lifecycle::Destroy,wall,input);
                                request=ash::ash_failed_frame(2,true,false).unwrap();
                            }
                            3=>break,
                            _=>unreachable!()
                        }
                    }
''')
    path.write_text(s)
