"""Run the committed tests for one module and their transitive K dependencies."""
import re, sys, subprocess
name=sys.argv[1]
sys.argv[1:]=["replay"]
# Use the identical input ordering, imports and text as the full replay.
from run import raw, vectors, work, laser, verify_entry
import json
suite={
    'config_windows': 'window_',
    'session_buffers': 'loan_',
    'session': 'session_|install_previous',
    'flow': 'flow_|clock_resume|session_header',
    'install': 'install_',
    'refresh': 'refresh_|detach|retry_schedule',
    'guards': 'config_guards|transport_guards|browser_|session_projection|clock_resume',
    'browser': 'browser_|query_windows|empty_authorization',
    'lib': 'key_|short|utf8',
    'error': 'error_|storage_error_map|retry_schedule|diagnostic',
    'config': 'cfg_|normal_|config_|callback_|query_|scheme_',
    'transport': 'wire_|refusal_|transport_|loopback_|body_|receipt_',
    'record': 'record_|duration_',
}
joined=raw+vectors()
defs={}
for chunk in re.split(r'(?m)(?=^(?:pub )?(?:fn|const|record|sum) )',joined.replace('@export_abi\n','')):
    decl=re.match(r'(?:pub )?(?:fn|const|record|sum) (\w+)',chunk)
    if decl:
        assert decl[1] not in defs
        defs[decl[1]]=chunk
todo=[k for k in defs if re.match(r'test_oa_(?:'+suite.get(name, '.*')+')',k)]
assert todo
seen=set()
while todo:
    key=todo.pop()
    if key in seen: continue
    seen.add(key)
    todo.extend(set(re.findall(r'\b\w+\b',defs[key])).intersection(defs)-seen)
path=work/"focus.lsrk"
path.write_text("".join(v for k,v in defs.items() if k in seen))
test=subprocess.run([laser,"test",path,"--json"],stdout=subprocess.PIPE,text=True)
print(test.stdout,end="")
verify_entry(json.loads(test.stdout),path,sorted(k for k in seen if k.startswith("test_")))
sys.exit(test.returncode)
