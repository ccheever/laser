"""Count actual foreign calls within each audited entry, including forwarded calls."""
from pathlib import Path
import os,re,subprocess

maps={
    'index.default':'fork','index.clone':'fork','index.drop':'retire','index.write':'change',
    'index.count':'count','index.len':'count','index.get':'position','index.indexed':'position',
    'index.insert':'change','index.remove':'change','readers.member':'position',
    'readers.count':'count','readers.contains':'count','readers.add':'change',
    'readers.change':'change','readers.cells':'next_cell','readers.ids':'count',
}
runs={
    'new':'seal','view':'view','map_old':'position','index_of':'lookup',
    'identities':'cp_rows_identities','structure_runs':'cp_rows_structure_runs',
    'identity':'cp_rows_recurring','stands':'cp_rows_recurring','same_item':'cp_rows_identical',
    'at':'cp_rows_recurring','unique_len':'cp_rows_recurring','identity_index':'cp_rows_recurring',
}
calls=sorted(set(maps.values())|set(runs.values()))

def binding(src,methods):
    for name in set(methods):
        tag=name if name.startswith('cp_rows_') else 'r#'+name
        m,=re.finditer(r'pub fn '+tag+r'\([^\n]*?\{',src)
        # Instrument the unsafe call site in the generated binding. An
        # early return before it cannot satisfy the wrapper's guard.
        at=src.index('unsafe {',m.end())+len('unsafe {')
        assert 'pub fn ' not in src[m.end():at]
        src=src[:at]+f' crate::witness::hit({calls.index(name)});'+src[at:]
    return src

def watch(src,names):
    for entry,call in names.items():
        name=entry.split('.')[-1]
        m,=re.finditer(r'fn '+name+r"(?:<'a>)?\([^\n]*?\{",src)
        at=m.end()
        if entry=='readers.cells':
            at=src.index('let mut cell=[0];',at)
            src=src[:at]+'let current=start?;'+src[at:].replace('self.0.token,start?,','self.0.token,current,',1)
            at+=len('let current=start?;')
        src=src[:at]+f'let _call=crate::witness::expect("{entry}",{calls.index(call)});'+src[at:]
    return src

def controls(folder,cmd,names):
    seen=[]
    for name in names:
        # Keep the correct return unchanged, withholding only the receipt.
        run=subprocess.run(cmd,cwd=folder,env=dict(os.environ,CP_ROWS_SILENT=name),
                           capture_output=True,timeout=30)
        assert run.returncode==101 and ('missing K call in '+name).encode() in run.stderr,(name,run.stderr[:300])
        seen.append(name)
    return seen

def module():
    return Path('oracle/witness.rs').read_text().replace('CALL_COUNT',str(len(calls)))
