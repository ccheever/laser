"""Copy test bodies verbatim apart from module visibility and call interception."""
from pathlib import Path
import re,os,sys
crate=Path.cwd().name
ref=Path(os.environ['LANE_ROOT'])/'rust'/crate
dst=Path(sys.argv[1])
s=Path('oracle/vectors.rs').read_text()
cases=[]
def add(name,source):
    global s
    src=(ref/source).read_text()
    if source.startswith('src/'):
        src=src.split('#[cfg(test)]')[1].split('mod tests {')[1].rsplit('}',1)[0]
        src=src.replace('super::revision','crate::revision').replace('use super::*;', 'use crate::*;')
    if source=='tests/pieces.rs':
        src=src.replace('use exact_piece_table::','use crate::')
    if source=='tests/fixtures.rs':
        src=src.replace('#[path = "support/seeded.rs"]\nmod seeded;', 'pub mod seeded {\n'+(ref/'tests/support/seeded.rs').read_text()+'\n}')
        src=src.replace('    failures\n}', '    crate::observed(entries, &failures);\n    failures\n}')
    if source=='tests/reference.rs':
        src=src.replace('let committed =','crate::page(&page);\n    let committed =')
    if source=='src/render.rs':
        src=src.replace('use crate::Applicability;', '').replace('Range::in_text','crate::in_text')
    def register(m):
        fn=m[1]
        cases.append(name+'::'+('seeded::' if fn.startswith('seeded_') and name=='fixtures' else '')+fn+'();')
        return 'pub fn '+fn+'('
    src=re.sub(r'#\[test\]\s+fn (\w+)\(',register,src)
    s+='\nmod '+name+' {\n'+src+'\n}\n'
if crate=='piece-table':
    add('unit','src/source.rs')
    add('pieces','tests/pieces.rs')
else:
    for m in ['apply','render','revision']:add(m+'_cases','src/'+m+'.rs')
    add('fixtures','tests/fixtures.rs')
    add('reference','tests/reference.rs')
s+='\nfn main(){\n'+'\n'.join(cases)+'\nextra();\n}\n'
(dst/'harvest.rs').write_text(s)
print('harvested',len(cases),'Rust test bodies')
