"""Generate one selectable return-of-original fault for each installed body."""
from pathlib import Path
import os,json,re

source=Path('contract/cli/src')
work=Path(os.environ['MF_WORK'])
original=Path(os.environ['RUST_TREE'])/source
assert Path('.mf-copy').exists()
spec=Path(__file__).parent
# Read the exact entry list from the installer. Compare the expected replacement
# against the installed tree before splicing the unchanged reference body back.
replacements=[]
def collect(path,name,body):
    replacements.append((path,name,body))
from methods import methods
methods(collect)
names=[]
for path,name,body in replacements:
    names.append(name)
    current=source/(path+'.rs')
    before=(original/(path+'.rs')).read_text()
    m=re.search(r'(?m)^([ \t]*)(?:pub(?:\((?:crate|super)\))? )?fn '+name+r'\([^{}]*?\{',before)
    previous=before[m.end():before.index('\n'+m[1]+'}',m.end())]
    ret=m[0].rsplit('->',1)[1][:-1].strip() if '->' in m[0] else '()'
    new=body.replace('app_dir,path,input','app_dir,path.clone(),input.clone()').replace('app_dir,policy','app_dir,None')
    if name=='linked_locals':
        ret="Box<dyn Iterator<Item=&str> + '_>"
        new='Box::new('+new+')'
        previous='Box::new('+previous+')'
    if name=='load_tables':
        new=new.replace('manifest,policy','manifest,None')
    if name=='check':
        # The second branch must be able to discard the first call's rows.
        new='let mut output=Vec::new(); '+new.replace('issues.diagnostics.extend','output.extend')+'; if std::env::var("MF_BYPASS").as_deref()!=Ok("check"){issues.diagnostics.extend(output)}'
    if name=='generated_matches':
        new=new.replace('record.unwrap_or_default()', 'b"none"')
    wrapper=f'''let k_value: {ret} = (|| -> {ret} {{ {new} }})();
        if std::env::var("MF_BYPASS").as_deref()==Ok("{name}") {{
            {previous}
        }} else {{ k_value }}'''
    text=current.read_text()
    assert text.count(body)==1, name
    current.write_text(text.replace(body,wrapper))
p=source/'manifest/bridge.rs'
s=p.read_text()
def substitute(needle,replacement):
    global s
    assert s.count(needle)==1,needle
    s=s.replace(needle,replacement)
substitute('serde_json::to_vec(input)','serde_json::to_vec(&super::cli_mf_probe(op,input))')
substitute('a.secret.as_bytes()', 'b"probe"')
substitute('e.id.as_bytes()', 'b""')
substitute('cli_inspect(source, folder,', 'cli_inspect(source, if std::env::var("MF_PROBE").unwrap()=="inspect_bytes"{b"probe"}else{folder},')
substitute('cli_read_with_source_in(step, status,', 'cli_read_with_source_in(if step==0{1}else{step}, status,')
p.write_text(s)
with (source/'manifest.rs').open('a') as f:
    f.write('\n'+(spec/'control.rs').read_text())
(work/'control-list.json').write_text(json.dumps(names))
