"""Run committed differential cases which consume one implementation file."""
from check import *
from tempfile import TemporaryDirectory

operations={
    'states':[1],'svg':[2],'parts':[3,4,5],'names':[6],'roles':[6,7,8,9,10,15],
    'sound_walk':[11],'sounds':[11,16,20],'contrast':[12,13,14],
    'wire_names':[16,17,20],'miswiring':[16,17,18,19],'count_walk':[21],'count_syntax':[21],'counts':[21],'text_styles':[22]
}

def closure(program):
    heads=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|record|const) (\w+)',program,re.M))
    sections={m[1]:program[m.start():heads[j+1].start() if j+1<len(heads) else None] for j,m in enumerate(heads)}
    seen=set()
    pending=[name for name in sections if name.startswith('test_cl_wc_')]
    while pending:
        name=pending.pop()
        if name in seen:continue
        seen.add(name)
        body=re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*','',sections[name])
        pending.extend(set(re.findall(r'\b\w+\b',body)).intersection(sections)-seen)
    selected='\n'.join(s for name,s in sections.items() if name in seen)
    imports=''.join(m[0] for m in re.finditer(r'^from "[^"]+" import (.+)\n',program,re.M)
                    if any(name in selected for name in m[1].split(', ')))
    return imports+selected

def check(name):
    ops=operations.get(name,list(range(1,23)))
    rows=(oracle/'visitors.tsv').read_text().splitlines()
    rows=[line for line in rows if int(line.split('\t')[0]) in ops]
    with TemporaryDirectory(dir=work) as tmp:
        d=Path(tmp)
        source=library.join(d)
        tests=library.tests(rows,literal)
        if name=='sounds':tests+=replay((oracle/'vectors.tsv').read_text().splitlines())
        # Scope the mutation loop to the affected public visitors. Always
        # keep the malformed projection probe, which exercises op 1.
        program=source+'\n'+tests
        if name not in ('tree','dispatch'):
            def select(m):
                n=int(m[1])
                if n in ops or n==1:return m[0]
                return ''
            program=re.sub(r'^  if op==(\d+): return .*$',select,program,flags=re.M)
            if not any(12<=x<=15 for x in ops):
                program=re.sub(r'^  if op>=12.*$','',program,flags=re.M)
            program=closure(program)
        (d/'probe.lsrk').write_text(program)
        cmd=[laser,'test','probe.lsrk','--pilot-fuel','200000000','--native-timeout-ms','3600000']
        if '--fast' in sys.argv:cmd=[os.environ['WC_PILOT']]
        result=subprocess.run(cmd,cwd=d)
        sys.exit(result.returncode)

if __name__=='__main__':check(sys.argv[1])
