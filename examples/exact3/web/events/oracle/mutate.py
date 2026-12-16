"""Use the same committed replay in an isolated mutation directory."""
import hashlib, json, os, subprocess, shutil, sys
from peers import tested, shared
from pathlib import Path as P

root = P.cwd()
source = P(os.environ['EVENT_ROOT'])
for p in [source.parent/'types.lsrk',*(source/'vendor/base').glob('*.lsrk')]:
    shutil.copyfile(p,root/p.name)
lines='\n'.join(p.read_text() for p in sorted(root.glob('*.lsrk')) if (source/p.name).is_file()).splitlines()
body='\n'.join(sorted(lines,key=lambda line:not line.startswith('from "')))
# Only rebuild the reachable definitions. Keep the same bodies and assertions.
import re
tests=P(os.environ['EVENT_TESTS']).read_text()
pieces=[body,tests]+[p.read_text() for p in (source/'vendor/base').glob('*.lsrk')]+[(root/'types.lsrk').read_text()]
pieces.append(re.sub(r"(?m)^(?:  )+",lambda m:"\t"*(len(m[0])//2),(source/"vendor/web_events_location.lsrk").read_text()))
defs={}
for part in pieces:
    for m in re.finditer(r'(?m)^(?:pub )?(?:fn|record|const) (\w+)\b[^\n]*(?:\n(?:\t|  )[^\n]*)*',part):
        defs[m[1]]=m[0]
changed=set(re.findall(r'(?m)^(?:pub )?(?:fn|record|const) (\w+)',(root/os.environ['EVENT_FILE']).read_text()))
def symbols(code):
    return set(re.findall(r'\b\w+\b',code)) & defs.keys()
used={n for n,src in defs.items() if n.startswith('test_web_') and (symbols(src)&changed or 'web_events_expect_lower' in src and 'web_events_lower' in changed)}
if not used: raise RuntimeError('no tests exercise '+str(changed))
# Exercise the private scalar writer through the public Rust diagnostics.
if 'web_events_debug' in changed:
    used.update(n for n,src in defs.items() if n.startswith('test_web_') and 'web_focus_error(' in src)
if any(re.search(r'\b(web_active_|plan_reader_|plan_bytecode_)',src) for n,src in defs.items() if n in changed):
    used.add('base_validate')
pending=list(used)
while pending:
    for name in symbols(defs[pending.pop()])-used:
        used.add(name)
        pending.append(name)
projected='\n'.join(src for n,src in defs.items() if n in used)
if re.search(r'\b(web_active_|plan_reader_|plan_bytecode_)',projected):
    from peers import active_code
    projected=active_code(source)+'\n'+projected
if 'web_view_' in projected:
    projected=(source.parent/'shared/plan_view.lsrk').read_text()+'\n'+projected
(root/'mutant.lsrk').write_text(projected)
if sys.argv[1:]==['--digest']:
    digest=hashlib.sha256()
    digest.update(os.environ['K_PIN'].encode())
    # The projection includes the selected vectors and exact assertion
    # bodies. Include external dependencies even when no helper is selected.
    for p in (root/os.environ['EVENT_FILE'],root/'mutant.lsrk',source.parent/'types.lsrk',
              *shared(source),*sorted((source/'vendor').rglob('*.lsrk')),
              *(source/'oracle'/f for f in ('mutate.py','audit.sh','peers.py','wasm.mjs'))):
        digest.update(hashlib.sha256(p.read_bytes()).digest())
    print(digest.hexdigest())
    sys.exit(0)
if sys.argv[1:]==['--native']:
    src=root/'mutant.lsrk'
    cmd=[os.environ['LASER'],'test',src,'--json','--native-timeout-ms','3600000','--pilot-fuel','200000000']
    result=tested(json.loads(subprocess.check_output(cmd)),src)
    assert result['passed']==sum(n.startswith('test_web_') for n in used)
    sys.exit(0)
subprocess.run([os.environ['LASER'],'build','mutant.lsrk','--lean','--release',
                '--target=wasm32','-o','mutant.wasm'],check=True)
subprocess.run(['node',source/'oracle/wasm.mjs','mutant.wasm'],check=True,timeout=15)
