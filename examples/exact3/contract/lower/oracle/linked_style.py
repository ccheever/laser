"""Exercise the CLI row projection, lower atom store and kernel color link together."""
import hashlib
import re
import shutil
from cli import check_consumer, declarations, sibling_ops, stage_cli
from join import joined, library, src


def check_linked_style(work):
    work.mkdir(parents=True)
    for path in (src/'types.lsrk',src/'vendor/base/table.lsrk',src/'shared/cli_rows.lsrk'):
        shutil.copyfile(path,work/path.name)
    stage_cli(src,work)
    # Keep the linked kernel in its own module. Its private math and
    # motion functions overlap declarations in the flat lower build.
    kernel=src/'vendor/kernel/style/linked.lsrk'
    # The bundle includes two public records from base. Compare the
    # layouts before staging them as imports, exactly once per type.
    header,parts=declarations(kernel.read_text())
    _,base=declarations((work/'fields.lsrk').read_text())
    shared=base.keys() & parts.keys()
    assert shared=={'base_Decimal','base_Width'}
    for k in shared:
        if parts[k].strip()!=base[k].strip():
            raise ValueError(f'Linked kernel differs from base record {k}')
    body=''.join(v for k,v in parts.items() if k not in shared)
    used=set(re.findall(r'\b\w+\b',body))
    imports=''.join(f'from "fields.lsrk" import {k}\n' for k in sorted(shared & used))
    (work/kernel.name).write_text(imports+header+body)
    files=['tags/valued','tags/validation','styles/words','styles/lengths',
           'styles/atom_style','styles/atom_store']
    text=library(syntax=True)+'\n'+'\n'.join(joined(src/(name+'.lsrk')) for name in files)
    fields=joined(src/'vendor/base/fields.lsrk').expandtabs(2)
    ops=sibling_ops(text,fields,{'cl_styles_atom_style','cl_styles_atom_store'})
    (work/'atom_ops.lsrk').write_text(ops)
    result=check_consumer(src,work,(src/'oracle/linked_style.lsrk').read_text())
    result['kernel_sha256']=hashlib.sha256(kernel.read_bytes()).hexdigest()
    result['siblings']={k:hashlib.sha256((work/(k+'.lsrk')).read_bytes()).hexdigest()
                        for k in ('atom_ops','cli_rows','rows_ops','types','table','fields','linked')}
    return result


if __name__=='__main__':
    import argparse
    import json
    from pathlib import Path
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('destination',type=Path)
    work=parser.parse_args().destination
    result=check_linked_style(work)
    (work/'report.json').write_text(json.dumps(result,indent=2)+'\n')
