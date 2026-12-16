from pathlib import Path
def session(s):
    def replace(old,new):
        nonlocal s
        assert s.count(old)==1,old
        s=s.replace(old,new)
    def span(a,b,new):
        start=s.index(a)
        replace(s[start:s.index(b,start)],new)
    replace('use super::{c_void,','use crate::k_canvas as k;\nuse super::{c_void,')
    span('        let drawers: Vec<String>', '        let plan =','''        let mut names=vec![k::AppleSpan::default();roster.len()/2];
        let mut text=vec![0;roster.len()];
        let n=k::apple_canvas_roster(&roster,&mut names,&mut text).unwrap();
        if n<0 {return Err("invalid canvas-drawers.json".into())}
        let names=&names[..n as usize];
        let drawers:Vec<_>=names.iter().map(|s|std::str::from_utf8(&text[s.start as usize..][..s.len as usize]).unwrap()).collect();
''')
    admission=Path(__file__).with_name('admission.rs').read_text()
    replace('use crate::k_canvas as k;', 'use crate::k_canvas as k;\nmod canvas_admission {\n'+admission+'}\n')
    span('        for canvas in plan','        let core =', '''        let kinds:Vec<_>=plan.nodes.iter().map(|n|n.node_type).collect();
        if let Some(name)=canvas_admission::surfaces(&kinds,exact_schema::NodeType::Canvas as u8,
            names,&text,has_undrawn,|i|plan.nodes.get(i).unwrap().surface
                .map(|surface|plan.str(plan.surface(surface).name)).unwrap_or("")) {
            return Err(canvas_message(4,0,name));
        }
''')
    span('            |drawing| {','            move |capability, reply|', '''            |drawing| preflight(&drawing.lists),
''')
    replace('use super::canvas_commands::{lower, records, validate, Command};','use super::canvas_commands::{preflight, Command};')
    replace('struct Wake {','struct Wake {\n    holds: std::sync::Mutex<k::AppleWake>,')
    replace('let wake = Wake {','let wake = Wake {\n        holds: std::sync::Mutex::new(k::apple_canvas_wake_open(context as u64).unwrap()),')
    replace('(self.release)(self.context);','if k::apple_canvas_release(self.holds.get_mut().unwrap()).unwrap()==701 {(self.release)(self.context);}')
    replace('(self.signal)(self.context);','''let op=k::apple_canvas_signal(&mut self.holds.lock().unwrap()).unwrap();
        if op==700 {
            (self.signal)(self.context);
            assert_eq!(k::apple_canvas_release(&mut self.holds.lock().unwrap()).unwrap(),0);
        }''')
    replace('frame.scene.header.whole == 0 && engine.drawing_only()', 'k::apple_canvas_drawing_only(frame.scene.header.whole!=0,engine.drawing_only()).unwrap()')
    replace('*first == *second','''{
            let (a,b)=((*first).construction,(*second).construction);
            k::apple_canvas_shown_identity_same(a.session,a.generation,b.session,b.generation,a.stamp==b.stamp).unwrap()
        }''')
    replace('(*raw.cast::<Session>()).field_edit_queued(exact_scene::Target::new(0, node, generation))','''let key=k::apple_canvas_field_edit_queued(node,generation).unwrap();
    (*raw.cast::<Session>()).field_edit_queued(exact_scene::Target::new(0,(key>>32) as u32,key as u32))''')
    replace('Ok(changed) => changed,','Ok(changed) => k::apple_canvas_appearance(false,changed).unwrap(),')
    replace('session.error = error;\n            true','session.error = error;\n            k::apple_canvas_appearance(true,false).unwrap()')
    replace('Some(exact_engine_api::Answered::Node(Some(node))) => node,','Some(exact_engine_api::Answered::Node(Some(node))) => k::apple_canvas_test_node(slice::from_raw_parts(bytes,len),node).unwrap(),')
    replace('held.scene.copied_side_rows-before','k::apple_canvas_apply_drawing(before as u64,held.scene.copied_side_rows as u64).unwrap() as usize')
    span('    if count == 0 {','        return session.record(Err(\n            "image sizes','''    let action=k::apple_canvas_image_sizes(count as u64,!snapshot.is_null(),!records.is_null(),!arena.is_null(),bytes as u64).unwrap();
    if action==0 { return true; }
    if action==2 {
''')
    replace('Verdict::Accepted | Verdict::Idle | Verdict::Dropped => Ok(()),','''v if k::apple_canvas_image_reply(match v {
                Verdict::Accepted=>4,Verdict::Idle=>5,Verdict::Dropped=>0,_=>7
            }).unwrap()=>Ok(()),''')
    replace('    session\n        .engine\n        .as_ref()\n        .is_some_and(|loaded| loaded.engine.waiting_on_canvas_mount())','''    k::apple_canvas_waiting_on_mount(session.engine.is_some(),
        session.engine.as_ref().is_some_and(|e|e.engine.waiting_on_canvas_mount())).unwrap()''')
    return s
