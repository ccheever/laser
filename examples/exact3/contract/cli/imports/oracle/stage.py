from pathlib import Path
import re, shutil

def stage(repo, work):
    vendor=repo/'vendor'
    text=vendor/'base/text.lsrk'
    latest=sorted((repo/'../../../base/snapshot').glob('[0-9]*'))[-1]
    assert text.read_bytes()==(latest/text.name).read_bytes()
    print('text.lsrk matches',latest.name)
    shutil.copyfile(text,work/text.name)
    for item in ['shared/shared.lsrk','shared/diagnostics.lsrk','shared/context.lsrk','paths/workspace_policy.lsrk']:
        shutil.copyfile(repo.parent/item,work/Path(item).name)
    # The syntax group normally joins its whole compiler. Select the
    # exact declarations reached by cs_refusal in that group's order.
    syntax=vendor/'contract/syntax'
    sections=[]
    for path, names in [('shared.lsrk',['CS_NONE']),('lex/lib.lsrk',['cs_bytes']),
                        ('members/idioms.lsrk',['CS_NOW_REFUSED','cs_refusal'])]:
        raw=(syntax/path).read_text()
        for name in names:
            match=re.search(r'^(?:const |(?:pub )?fn )'+name+r'\b.*(?:\n[ \t].*)*',raw,re.M)
            assert match, name
            sections.append(re.sub(r"(?m)^ +",lambda m:"\t"*(len(m[0])//2),match[0]))
    files=(repo/'order').read_text().split()
    headers=['from "text.lsrk" import base_find, base_compare, base_validate, base_scalar, base_whitespace']
    for module in files:
        body=[]
        for line in (repo/(module+'.lsrk')).read_text().splitlines():
            (headers if line.startswith('from "') else body).append(line)
        sections.append('\n'.join(body))
    source='\n'.join(headers)+'\n\n'+'\n\n'.join(sections)+'\n'
    (work/'imports.lsrk').write_text(source)
    return source
