"""Runtime controls use the same maps and provider enum as the differential."""
import os
import re

def instrument(src):
    calls=set(re.findall(r'k::xcli_(?:site|admission)_(\w+)\(',src))
    assert calls=={'new','add','ids','capacity'}, calls
    def change(old,new):
        nonlocal src
        assert src.count(old)==1,old
        src=src.replace(old,new)
    change('let capacity = k::xcli_admission_capacity',
           'if fault("skip_capacity") {return current.max(required)}\n    let capacity = k::xcli_admission_capacity')
    change('capacity as usize','if fault("replace_capacity") {current.max(required)} else {capacity as usize}')
    change('Self { map: k::xcli_site_new().unwrap(), names: Vec::new(), rows: Vec::new() }',
           '''let mut value = Self {
            map: if fault("skip_new") {Default::default()} else {
                let s = k::xcli_site_new().unwrap();
                STARTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                s
            },
            names: Vec::new(),
            rows: Vec::new(),
        };
        if fault("replace_new") {
            value.add("unrequested", None);
        }
        value''')
    change('let [tag,a,b]', '''if fault("skip_add") {return}
        let old = self.map;
        let [tag,a,b]''')
    change('    }\n\n    fn ids', '''        if fault("replace_add") { self.map = old; }
    }

    fn ids''')
    change('let mut ids=vec!', 'if fault("skip_ids") {return vec![]}\n        let mut ids=vec!')
    change('return ids;', 'return if fault("replace_ids") {vec![0,0,0]} else {ids};')
    return src+'''
static STARTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn capacity() -> usize { site_capacity(7,8) }
pub fn starts() -> usize { STARTS.load(std::sync::atomic::Ordering::Relaxed) }
fn fault(name: &str) -> bool {
    std::env::var("XCLI_MAP_FAULT").as_deref() == Ok(name)
}
''',sorted(calls)

def controls(run,oracle,w):
    path=w/'site_map.rs'
    src=(oracle/'adapter/site_map.rs').read_text()
    changed,calls=instrument(src)
    path.write_text(changed)
    # A zeroed map equals the initial value. Include the actual call
    # count in the comparison so skipping the constructor is observable.
    probe=(w/'site_map_cases.rs').read_text()
    report='println!("{} {}",events,changed);'
    assert probe.count(report)==1
    (w/'map_control.rs').write_text(probe.replace(report,
        'println!("{} {} {} {} {}",events,changed,client::starts(),count,client::capacity());'))
    output={}
    try:
        run.link(w/'map_control.rs','control_map','-L','.','-lstatic=manual')
        os.environ['XCLI_CONTROL']='1'
        for name in ['baseline']+[mode+'_'+call for call in calls for mode in ('skip','replace')]:
            os.environ['XCLI_MAP_FAULT']=name
            events,diffs,starts,maps,capacity=map(int,run.run(w/'control_map').split())
            assert events==2048 and maps>0
            assert starts==(0 if name=='skip_new' else maps),name
            assert capacity==(8 if name.endswith('_capacity') else 14),name
            assert diffs==(0 if name in ('baseline','skip_new','skip_capacity','replace_capacity') else maps),name
            assert (diffs==0 and starts==maps and capacity==14)==(name=='baseline'),name
            output[name]=dict(maps=maps,changed=diffs,starts=starts,capacity=capacity)
    finally:
        path.write_text(src)
        os.environ.pop('XCLI_CONTROL',None)
        os.environ.pop('XCLI_MAP_FAULT',None)
    run.report['site_map_controls']=output
    print('Site map controls',output,flush=True)
