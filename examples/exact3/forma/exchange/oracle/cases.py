"""Run all case bodies against both public libraries and compare complete calls."""
from pathlib import Path
import hashlib
import re

def write(c,folder):
    suite=(folder/'forma/tests/it/import_kinds.rs').read_text()
    names=re.findall(r'(?m)^#\[test\]\s+fn (\w+)\(\)',suite)
    assert len(names)==13
    dst=folder/'forma/examples/exchange_cases'
    suite=suite.replace('#[test]','')
    wrappers=[]
    for module,entry,arg,with_vocab in (
        ('astryx','import','str',True),('shadcn','import','str',True),
        ('dtcg','import','[(String,String)]',False),
        ('tailwind','import_with','str',True),('tailwind','import','str',False)):
        target=module+'::'+entry
        wrapper='observe_'+module+'_'+entry
        suite=suite.replace(target+'(',wrapper+'(')
        signature=',v:&exact_forma::Vocab' if with_vocab else ''
        suffix=',v' if with_vocab else ''
        wrappers.append(f'''
fn {wrapper}(source:&{arg},prefix:&str,d:&exact_forma::Design{signature})->Result<Import,Vec<exact_forma::Diagnostic>>{{
    let answer={target}(source,prefix,d{suffix});
    println!("call\\t{target}\\t{{:?}}\\t{{:?}}\\t{{:?}}\\t{{:?}}\\t{{:?}}",source,prefix,d,{("v" if with_vocab else "()")},answer);
    answer
}}
''')
    assert not re.search(r'(?:astryx|shadcn|dtcg|tailwind)::import(?:_with)?\(',suite)
    code='#[path="../../tests/it/common.rs"] mod common;\nmod cases {\n'+suite+'\n'.join(wrappers)
    code+='\npub fn run(){\n'+''.join(f'println!("case\\t{key}");{key}();\n' for key in names)+'}}\nfn main(){cases::run()}\n'
    c.write(dst/'main.rs',code)
    return names

def compare(c,stock):
    counts=[]
    original=None
    for folder in [stock,c.work/'integrated']:
        names=write(c,folder)
        raw=c.cargo(folder,'run','-p','exact-forma','--example','exchange_cases',env={'FORMA_ABI':str(c.abi)})
        if original is not None:
            assert raw==original,'public import call drift'
            continue
        original=raw
        for line in raw.splitlines():
            stage,key,*rest=line.split('\t')
            if stage=='case':
                counts.append([key,0])
            else:
                assert stage=='call' and len(rest)==5
                counts[-1][1]+=1
        assert [item[0] for item in counts]==names and all(item[1] for item in counts)
    c.stage['import_kinds']={'cases':dict(counts),'calls':sum(n for _,n in counts),
        'input_and_output_sha256':hashlib.sha256(original.encode()).hexdigest()}
