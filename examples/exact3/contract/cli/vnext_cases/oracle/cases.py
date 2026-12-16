"""Attach recorders to public inputs without patching any CLI library."""
import json
import os
from pathlib import Path
import re

import shutil
import group_runner as g

groups = ['it/llp1259', 'it/llp1261', 'vnext/llp1223_001', 'vnext/llp1223_002', 'vnext/llp1223_003', 'vnext/main']
w = g.work

common=g.repo.parent/'corpus_cases/oracle'

def stage_group(group,module):
    src = (g.rust/('contract/cli/tests/'+group+'.rs')).read_text()
    names = re.findall(r'^#\[test\]\s*fn (\w+)\(',src,re.M)
    assert len(names)==src.count('#[test]') and names
    src = src.replace('#[test]','')
    src=src.replace('../../../corpus/',str(g.rust/'contract/corpus')+'/')
    src=src.replace('contract::compile','crate::entry::compile')
    src=src.replace('contract::lean::lean','crate::entry::lean')
    src=src.replace('contract::bake(', 'crate::entry::bake(')
    (w/'additional.rs').write_text((common/'additional.rs').read_text()+'\n'+
                                   (g.oracle/'additional.rs').read_text())
    src=src.replace('contract_syntax::fmt::format(', 'crate::entry::format(')
    src=src.replace('../fixtures/',str(g.rust/'contract/cli/tests/fixtures')+'/')
    src=src.replace('../../../../semantics/',str(g.rust/'semantics')+'/')
    src=src.replace('contract_syntax::parse(', 'crate::entry::parse(')
    src=src.replace('contract::testing::compile_snapshot(', 'crate::entry::compile_snapshot(')
    src=src.replace('env!("CARGO_MANIFEST_DIR")',json.dumps(str(g.rust/'contract/cli')))
    if group=='vnext/main':
        src=src[:src.index('#[path =')] + src[src.index('use crate::exact_runner::Kernel;'):]
        src=src.replace('use exact_runner::{','use crate::exact_runner::{')
        src=re.sub(r'contract_syntax::parse_cst\(([^()]+)\)',r'contract_syntax::parse_cst(crate::entry::cst_input(\1))',src)
        src=src.replace('measure_edit_geometry(indent_base, indent_wrapped, indent_slipped)', 'measure_edit_geometry(crate::entry::cst_input(indent_base),crate::entry::cst_input(indent_wrapped),crate::entry::cst_input(indent_slipped))')
        src=src.replace('why_json(&parsed, "doubled")','why_json(&parsed, crate::entry::query("doubled"))')
    if group=='vnext/llp1223_001':
        assert groups[5]=='vnext/main'
        src=src.replace('use crate::{boot','use crate::observed_5::{boot')
    src=src.replace('std::fs::write(', 'crate::entry::observed_write(')
    for call in ['why_path_json','verify_previews_path_json','check_path','check_and_fix_path','edits::check_path_source']:
        src=src.replace('contract::'+call+'(', 'crate::entry::'+call.split('::')[-1]+'(')
    src=src.replace('session.set_contract_overlays(vec![','crate::entry::cst_input(&caltrain_src_stripped);crate::entry::cst_input(&widget_stripped);session.set_contract_overlays(vec![')
    if group=='vnext/llp1223_001':
        variants=['nested_hover','bad_media','diff_hover','with_style_ok','with_style_svg','bad_with_style']
        body=src[src.index('fn llp1223_zero_silent'):src.index('fn llp1223_honest')]
        probe='let _=crate::entry::compile_path(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/hello/app.contract"));\n'
        for var in variants:
            start=body.index('let '+var+' = r')
            decl=re.match(r'let \w+ = r(#+)".*?"\1;',body[start:],re.S)[0]
            probe+=decl+'\nlet _=crate::entry::compile('+var+');\n'
        src+='\nfn probe_media(){'+probe+'}\n'
        names.append('probe_media')
    if group=='vnext/llp1223_003':
        body=src[src.index('fn llp1223_real_app_vnext'):]
        probe=body[body.index('let repo_root'):body.index('let canonical =')]+'''
            let _=crate::entry::canonical(&src);
        }
        for file in ["shop","caltrain","hello","notes"] {
            let path=repo_root.join(format!("apps/{file}/app.contract"));
            let _=crate::entry::compile_path(&path);
            if file=="shop" || file=="caltrain" {
                let _=crate::entry::verify_previews_path_json(&path,None,None);
            }
        }
        let caltrain_app=repo_root.join("apps/caltrain/app.contract");
        '''+body[body.index('let caltrain_src_stripped'):body.index('let caltrain_stripped_bytes')]+'''
        let _=session.compile_path(&caltrain_app);
        '''
        src+='\nfn probe_apps(){'+probe+'}\n'
        names.append('probe_apps')
    src=src.replace('contract_syntax::fmt::format_canonical(', 'crate::entry::canonical(')
    src=src.replace('contract_syntax::migrate::migrate(legacy_src)', 'contract_syntax::migrate::migrate(crate::entry::cst_input(legacy_src))')
    if group=='vnext/main':
        body=src[src.index('fn style_chrome_a11y_api_query'):src.index('fn compile_assert_holes')]
        bad=body[body.index('let bad_style ='):body.index('let err = crate::entry::compile(bad_style)')]
        src+='\nfn probe_chrome() {\n'+bad+'let _=crate::entry::compile(bad_style);\n}\n'
        names.append('probe_chrome')
    dispatcher='\npub fn cases() {match std::env::args().nth(1).as_deref(){\n'
    for name in names:
        dispatcher+=f'Some("{name}")=>{{crate::case("{name}");{name}()}},\n'
    (w/(module+'.rs')).write_text(src+dispatcher+'_=>unreachable!()}}\n')
    return names


def collect():
    from case_runner import build
    all_names=build(w,common,stage_group,groups,('contract_analyze',))
    results=[]
    for group in groups:
        names=all_names[group]
        dest=w/group
        dest.mkdir(exist_ok=True,parents=True)
        for i,name in enumerate(names):
            # Record the stock failure as well. A failed process must not
            # suppress the other tests or the already captured inputs.
            log=group.split('/')[-1]+'_'+str(i)
            rows=g.run(2,log,['./observer',name,group],exits=(0,-6,101))
            step=g.evidence['rungs']['2'][-1]
            status=step['exit']
            if status:
                g.evidence.setdefault('reference_failures',{})[name]=re.sub(r"\(\d+\) panicked","(worker) panicked",g.clean(rows[rows.find("thread 'main'"):][:750]))
            count=rows.count('call\t')
            assert count, name
            step.update(case=name,calls=count)
            for filename in ['calls','answers']:
                shutil.copyfile(w/(filename+'.bin'),dest/(filename+str(i)+'.bin'))
            shutil.copyfile(w/(log+'.log'),dest/(str(i)+'.log'))
            results.append([group,name,i,count,status])
    (w/'observed.json').write_text(json.dumps(results,indent=2))
    print(len(results),'test bodies',sum(r[3] for r in results),'calls')
    return results
