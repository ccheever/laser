"""Use the published grants origin and name closure in dependency order."""
from pathlib import Path
import re
def grants(vendor, work):
    texts(vendor, work)
    declarations = {}
    for path in sorted((vendor/'grants').glob('*.lsrk')):
        s=path.read_text()
        matches=list(re.finditer(r'(?m)^((?:@\w+\n)*(?:pub )?(?:fn|record|sum|const) (\w+)\b)',s))
        for i,m in enumerate(matches):
            end=matches[i+1].start() if i+1<len(matches) else len(s)
            declarations[m[2]]=s[m.start():end]
    needed={'gr_valid_name','gr_origin_of'}
    pending=list(needed)
    while pending:
        words=set(re.findall(r'\b\w+\b',re.sub(r'(?m)^\s*//.*','',declarations[pending.pop()])))
        new=(words & declarations.keys())-needed
        pending.extend(new)
        needed.update(new)
    text='\n'.join(v for k,v in declarations.items() if k in needed)
    (work/'origin.lsrk').write_text('from "text.lsrk" import base_compare, base_scalar, base_validate\n'+text)
    grammar=(vendor/'forma/core/grammar.lsrk').read_text()
    debug=(vendor/'forma/transactions/debug.lsrk').read_text()
    pieces=['from "text.lsrk" import base_scalar',grammar.splitlines()[3],
            grammar[grammar.index('fn forma_add('):grammar.index('fn forma_string(')],
            debug.split('@export_abi')[0],'''pub fn cli_mf_debug(s: Slice[u8], edit dst: Slice[u8], pos: u32) -> u32:
	facets no_gc, fuel
	return forma_debug(s:, edit dst:, pos:)
''']
    (work/'debug_name.lsrk').write_text('\n'.join(pieces))
    spelling=(vendor/'contract/syntax/tree/spelling.lsrk').read_text()
    (work/'spelling.lsrk').write_text('from "text.lsrk" import base_compare\n'+spelling.split('// Candidates are')[0])

def texts(vendor, work):
    import shutil
    local=Path(__file__).resolve().parents[1]/'vendor/plan/texts'
    shutil.copyfile(local.parent/'shared/records.lsrk',work/'records.lsrk')
    shutil.copyfile(vendor.parent/'shared/diagnostics.lsrk',work/'diagnostics.lsrk')
    declarations={}
    for path in [vendor/'plan/writer.lsrk',*sorted(local.glob('*.lsrk'))]:
        s=path.read_text()
        matches=list(re.finditer(r'(?m)^((?:@\w+\n)*(?:pub )?(?:fn|record|sum|const) (\w+)\b)',s))
        for i,m in enumerate(matches):
            end=matches[i+1].start() if i+1<len(matches) else len(s)
            declarations[m[2]]=s[m.start():end]
    needed={'plan_validate_message','plan_placeholders'}
    pending=list(needed)
    while pending:
        words=set(re.findall(r'\b\w+\b',re.sub(r'(?m)^\s*//.*','',declarations[pending.pop()])))
        new=(words & declarations.keys())-needed
        pending.extend(new)
        needed.update(new)
    body='\n'.join(v for k,v in declarations.items() if k in needed)
    (work/'messages.lsrk').write_text('from "records.lsrk" import PlanText\nconst PLAN_NONE: u32=4294967295\n'+body)
