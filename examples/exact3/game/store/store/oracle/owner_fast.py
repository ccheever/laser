"""Run one owner's fixed transactions without compiling Rust for a fault."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import textwrap

import schema

def replay(unit,fixture):
    # Lift the owner fields to locals and pass their exclusive loans to the
    # unchanged method bodies. The second stage tests the actual session.
    preamble,body=re.split(r'^owner \w+:\n',unit.read_text(),flags=re.M)
    fields,methods=body.split('\n\tfn ',1)
    names=re.findall(r'^\t(\w+): ',fields,re.M)
    args=', '.join('edit '+line.strip().split('=')[0] for line in fields.splitlines() if line.strip())
    locals_=''.join('\tvar '+line.strip()+'\n' for line in fields.splitlines() if line.strip())
    calls=', '.join('edit '+name+':' for name in names)
    methods=textwrap.dedent('\tfn '+methods)
    methods=re.sub(r'^fn (gs_\w+)\(',r'fn \1('+args+', ',methods,flags=re.M)
    transactions=fixture.read_text().replace('FIELDS',calls)
    # Force one allocation refusal at a time, then retry the transaction.
    # No production limit is lowered to make this failure reachable.
    if fixture.stem=='schema_fast':
        methods=methods.replace('fn gs_schema_list(', 'fn gs_schema_list(fail_at: u32, ')
        methods=methods.replace('fn gs_schema_member(', 'fn gs_schema_member(fail_at: u32, ')
        for n,site in enumerate(['bases.push','edges.push','keys.push','gs_listed_register'],1):
            methods=methods.replace('if not '+site+'(',f'if fail_at=={n} or not '+site+'(')
        transactions=re.sub(r'gs_schema_(list|member)\(',r'gs_schema_\1(fail_at: 0, ',transactions)
        transactions=re.sub('fail_at: 0, FAIL([1-4]), ',r'fail_at: \1, ',transactions)
    unit.write_text(preamble+methods+'\npub fn test_gs_session() -> bool:\n'+locals_+transactions)
    result=subprocess.check_output([os.environ['LASER'],'test',unit,'--json'],text=True)
    report=json.loads(result)
    entry,=report['entries']
    assert report['ok'] and entry['status']=='complete' and entry['path']==str(unit) and report['passed']==1


if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        assert sys.argv[1]=='store/schema_owner.lsrk'
        replay(schema.assemble(Path(tmp)),Path(__file__).with_name('schema_fast.lsrk'))
