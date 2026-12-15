from pathlib import Path
import json,os

def policies(root,work,run,libs):
    src=root/'web/src'
    shortcuts=(src/'shortcuts.rs').read_text()
    tooltip=(src/'tooltip.rs').read_text()
    (work/'shortcuts_original.rs').write_text(shortcuts[shortcuts.index('use serde'):shortcuts.index('pub(crate) fn read')]+'''
    pub fn check(v:&serde_json::Value,s:&[u32],data:&[u8],rows:&[u32])->Option<String>{
        let policy:Policy=match serde_json::from_value(v.clone()){Ok(p)=>p,Err(e)=>return Some(e.to_string())};
        for (i,list) in [policy.in_editors,policy.repeat,policy.when_hidden].iter().enumerate(){
            let at=s[i] as usize;
            let mut actual=vec![];
            if at!=0{
                for j in (at+5..rows[at+1] as usize).step_by(5){
                    actual.push(std::str::from_utf8(&data[rows[j+3] as usize..rows[j+4] as usize]).unwrap());
                }
            }
            assert_eq!(list,&actual,"{v}");
        }
        None
    }
    ''')
    (work/'tooltip_original.rs').write_text(tooltip[tooltip.index('use serde'):tooltip.index('impl Policy')]+'''
    pub fn check(v:&serde_json::Value,s:&[u32])->Option<String>{
        let p=match Policy::deserialize(v){Ok(p)=>p,Err(e)=>return Some(e.to_string())};
        let expected=[p.dismiss_on_keydown as u32,p.placement as u32,p.viewport_inset as u32,
            p.show_shortcuts as u32,p.focus_delay_ms.unwrap_or(180) as u32,p.hover_delay_ms.unwrap_or(380) as u32,
            p.pointer_center_max_width as u32,p.follow_on_resize as u32];
        assert_eq!(s,expected,"{v}");
        None
    }
    ''')
    for name in ('policies.rs','adapter/value.rs'):
        (work/Path(name).name).write_bytes(Path('oracle',name).read_bytes())
    extern=[]
    for name in ('serde','serde_json'):
        lib=next(f for f in libs if f.name.startswith('lib'+name+'-'))
        extern.extend(['--extern',name+'='+str(lib)])
    run('rustc','--edition=2021','-O',work/'policies.rs',*extern,'@'+str(work/'deps.rsp'),
        '-L',work,'-lstatic=webevents','-o',work/'policies')
    counts,numbers=json.loads(run(work/'policies'))
    assert all(n>0 for n in counts) and min(sum(counts[:2]),sum(counts[2:]))>=1000000
    assert numbers==[250000,250000,500000]
    run('env','EVENT_SKIP=web_events_policy',work/'policies',fail=True)
    return dict(numbers=dict(zip(('u64','i64','finite_f64'),numbers)),shortcuts=counts[:2],tooltip=counts[2:],order=['accepted','refused'],bypass='web_events_policy')
