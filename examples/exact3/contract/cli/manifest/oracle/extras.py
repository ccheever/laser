"""Independently compiled manifest helpers and their boundary oracle."""
import json
import re
import shutil
from group_runner import run, work, evidence, repo, oracle, laser, rust, rustc, wasm_replay
from reference import references

MODULES=('publication','expression','directory')

def headers():
    folder=repo/'vendor/lower'
    foundation=(folder/'bytes.lsrk').read_text()
    fetches=(folder/'fetches.lsrk').read_text()
    parts=['from "text.lsrk" import base_validate',
           foundation[foundation.index('const CL_NONE:'):foundation.index('fn cl_same(')],
           fetches[fetches.index('fn cl_sources_valid'):fetches.index('fn cl_sources_control')],
           fetches[fetches.index('fn cl_sources_braces'):fetches.index('@export_abi\npub fn cl_sources_expressions')],
           fetches[fetches.index('fn cl_sources_lines'):fetches.index('// Statement rows')]]
    (work/'headers.lsrk').write_text('\n'.join(parts))

def replay_fixed(module):
    name=module+'_test.lsrk'
    shutil.copyfile(oracle/name,work/name)
    output=run(2,'replay_'+module,[laser,'test',name,'--native-timeout-ms','3600000','--pilot-fuel','200000000','--json'])
    result=json.loads(output)
    assert result['ok'] and [(x['path'],x['status']) for x in result['entries']]==[(name,'complete')]
    assert result['passed']==(work/name).read_text().count('pub fn test_cli_')>0
    evidence['rungs']['2'][-1].update(passed=result['passed'],arms=result['arms'])
    wasm_replay(module+'_wasm',[module])

def extras(build):
    headers()
    build('headers')
    build('codec')
    for module in MODULES:
        build(module)
        replay_fixed(module)
    replay_fixed('table')
    references(rust,work)
    bridge=(oracle/'adapter/bridge.rs').read_text()
    (work/'header_adapter.rs').write_text(bridge[bridge.index('fn headers('):])
    shutil.copyfile(oracle/'boundary.rs',work/'boundary.rs')
    rustc('boundary','boundary','-Lnative=.','-lstatic=headers','-lstatic=entries',*['-lstatic='+m for m in MODULES],deps=('contract_syntax','contract_lower','serde_json','exact_plan'))
    output=run(2,'boundary',['./boundary','1000000'])
    counts=re.findall(r'(\d+) (?:path displays|diagnostic batches|read errors|patterns|directory listings|header scans|tables)',output)
    assert len(counts)==7 and all(int(n)==1000000 for n in counts)
    evidence['rungs']['2'][-1].update(summary=output.strip(),seed=0x9e3779b9)
