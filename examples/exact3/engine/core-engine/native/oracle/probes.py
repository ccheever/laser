from pathlib import Path
import re
from adapter.install import link
from overlay import prepare, root, src, cargo, tmp, original

def source(file):
    return (Path('oracle')/file).read_text()

def function(body,name):
    start=body.index('fn '+name+'(')
    return body[start:body.index('\n}',start)+2]

def generated():
    from inputs import inputs
    prepare()
    link(root,tmp/'abi')
    data=(original/'engine/core-plan/src/native_tables.rs').read_text()
    refs=[]
    for name in ['grabber','closedby_value','part_value','autocomplete']:
        m=re.search(r'^( *)fn '+name+r'\(',data,re.M)
        end='\n'+m[1]+'}'
        refs.append(data[m.start():data.index(end,m.end())+len(end)])
    native=src/'native.rs'
    tab=src/'tab_bar.rs'
    # Compile both original and adapter bodies against the admission scene
    # in this scratch copy. Only the feature gates are left behind.
    refs.append(function(native.read_text(),'record_colour_scope'))
    refs.append(function(tab.read_text(),'encode_tab_spec'))
    refs.append('mod adapter { use super::*;')
    refs.append('pub(super) '+function(source('adapter/present.rs'),'record_colour_scope'))
    refs.append('pub(super) '+function(source('adapter/field.rs'),'field_result'))
    refs.append(source('adapter/transfer.rs')+'\n}')
    refs.append(source('generated_more.rs'))
    packet=source('adapter/packet.rs').split('    pub fn dialogs(')[0]+'}\n'
    with native.open('a') as out:
        out.write('\n#[cfg(test)] pub(crate) mod packet {\n'+packet+'}\n')
        out.write('#[cfg(test)]\n'+source('reference_navigation.rs'))
        out.write('#[cfg(test)]\n'+source('adapter/nav_publish.rs')
                  .replace('pub fn publish(', 'fn generated_nav(')
                  .replace('self.packet(reader, numbers, sides)?','self.packet(reader, numbers, sides)'))
        out.write('\n'+source('generated.rs').replace('// INSERT_REFERENCE','\n'.join(refs)))
    # Reuse a real reader epoch from the tab fixture. Expose the adapter's
    # publication body to the same plan, reader, numbers and scene tables.
    tabs=source('adapter/tab_publish.rs')
    body=tabs[tabs.index('        let (p, roots'):tabs.rindex('\n    }')].replace('&self.plan','plan')
    # Exercise both covered policies without requiring the canvas package.
    body=body.replace('cfg!(exact_canvas_images)', 'true')
    test=source('harvest_tabs.rs').split('#[test]')[1]
    test=test[:test.index('    for s in [')] + '    for s in [source.to_owned()] {\n' + test[test.index('        let plan ='):]
    call='publish(&self.plan, reader, numbers, tables, emit_covered);'
    assert tab.read_text().count(call)==1
    tab.write_text(tab.read_text().replace(call,call+'\n        #[cfg(test)] generated_publication(&self.plan,reader,numbers,tables);')+
                   '\n#[cfg(test)]\n'+source('adapter/tabs.rs').replace('fn inputs(', '#[cfg(test)] fn inputs(')+
                   '\n#[cfg(test)] fn generated_tabs(plan:&exact_plan::Plan,reader:&ReaderProjection,numbers:&NodeNumbers,tables:&mut Tables,portable:bool) {\n'+body+
                   '\n}\n'+source('generated_publication.rs')+'\n#[test]'+test)
    args=['-p','exact-core-engine','--lib','--','native::ce_generated::','ce_tab_inputs','--nocapture']
    with inputs():
        status,log=cargo('generated',*args)
    assert status==0
    count=int(re.search(r'native generated (\d+) each',log)[1])
    publication=re.search(r'native publication (\d+) each, tabs (\d+) published (\d+) omitted',log)
    assert int(publication[1])==count>=1_000_000
    for case in ['gradient_and_bytes','removed_child_reference','long_parts']:
        assert case+' ... ok' in log
    return dict(command='cargo test --offline --locked '+' '.join(args),
                scene='scene-admission.rs',cases_per_entry=count,
                tab_rows=int(publication[2]),tab_omissions=int(publication[3]),
                entries=['local_drop','gesture_spec','field','navigation_extract','dialog_entry',
                         'dialog_publish','publish_drop','publish_drag_offer','pixel','spec',
                         'collapse','record_colour_scope','navigation_publish','publish_tab_bars'])
if __name__=='__main__':
    print(generated())

def adapter_control():
    """Mutate the generated ABI only in scratch. Require a real assertion failure."""
    bindings=root/'engine/core-engine/ce-native-abi/lib.rs'
    saved=bindings.read_text()
    changed,count=re.subn(r'(?m)^(pub fn ce_\w+\(.* -> Result<.*LaserError> \{)$',
                          r'\1\nreturn Ok(Default::default());', saved)
    assert count and count==len(re.findall(r'^pub fn ce_',saved,re.M))
    args=['-p','exact-core-engine','--lib','--','native::']
    try:
        bindings.write_text(changed)
        status,log=cargo('skip',*args)
        failed=re.findall(r'^test (native::.+) \.\.\. FAILED$',log,re.M)
        assert status and failed and 'test result: FAILED' in log
    finally:
        bindings.write_text(saved)
    return dict(command='cargo test --offline --locked '+' '.join(args),entries_skipped=count,
                exit=status,failed=failed)

def stale_child():
    path=src/'native.rs'
    saved=path.read_text()
    args=['-p','exact-core-engine','--lib','--','native::ce_removed_child']
    try:
        path.write_text(saved+'\n'+Path('oracle/adapter/stale.rs').read_text())
        status,log=cargo('stale',*args)
        assert not status and 'native::ce_removed_child ... ok' in log
    finally:
        path.write_text(saved)
    return dict(command='cargo test --offline --locked '+' '.join(args),exit=status)
