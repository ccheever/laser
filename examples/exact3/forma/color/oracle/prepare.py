from pathlib import Path
import re,json

def cases(c,stock,name,values):
    text='BTreeSet::from(['+','.join(json.dumps(s,ensure_ascii=False)+'.to_owned()' for s in sorted(set(values)))+'])'
    c.write(stock/'forma/examples/inputs'/f'{name}.rs',text)

def prepare(c,stock):
    local=c.root/'color/oracle'
    parity=(stock/'forma/tests/it/parity.rs').read_text()
    literals=re.findall(r'"[^"]*"',parity.split('const LITERALS:')[1].split('= &[')[1].split('];')[0])
    assert len(literals)==24
    cases(c,stock,'color_literals',[json.loads(s) for s in literals])
    params=(stock/'forma/src/params.rs').read_text().split('#[cfg(test)]')[1]
    designs=[json.loads(s) for s in re.findall(r'"(?:[^"\\]|\\.)*"',params) if s.startswith('"forma t')]
    assert len(designs)==2
    designs+=(local/'param-bodies.txt').read_text().replace('|','\n').split('---\n')
    cases(c,stock,'param_designs',designs)
    tests=(stock/'forma/src/icon.rs').read_text().split('#[cfg(test)]')[1]
    texts=re.findall(r'sources\(r#"(.*?)"#\)',tests)+['icon()']
    assert len(texts)==9
    texts+=(local/'icons.txt').read_text().splitlines()+['','\u2003icon( sf\u2003"a"  )  ','icon(sf "a"\n, svg "a.svg")']
    for key in ('sf','material','svg','oops'):
        for s in ('','a','a9','a0','z','.','_','A','/',':','..','.svg','0','a.b','a/z.svg','/a.svg','a//b.svg','a/./b.svg','a/../b.svg','a/.../b.svg','a..svg','x:y.svg','a\\b.svg','path/a,b.svg','雪.svg','a".svg'):
            texts.append('icon('+key+' "'+s+'")')
    cases(c,stock,'icons',texts)
    literals=[json.loads(s) for s in re.findall(r'"(?:[^"\\]|\\.)*"',tests) if r'\n' in s]
    designs=[s for s in literals if s.startswith('forma ') and '{' not in s]
    designs+=['forma t\n\ntheme\n  ink = #000000\n\nicons\n'+s for s in literals if s.startswith('  icon.')]
    designs+=(local/'icon-bodies.txt').read_text().replace('|','\n').split('---\n')
    cases(c,stock,'icon_designs',designs)

def instrument(c,dst,example):
    local=c.root/'color/oracle'
    q=(c.root/'values/oracle/qpack.rs').read_text().split('fn qlength(')[0]
    example=example.replace('mod bound;',(c.root/'values/oracle/depth.rs').read_text()).replace('mod samples {','mod samples {\n'+q)
    c.write(dst.parent/'inputs/folds.txt',(local/'folds.txt').read_text())
    p=dst/'icon.rs'
    c.write(p,p.read_text()+'\npub(crate) fn source_probe(s:&str)->Result<[Option<String>;3],String>{sources(s)}\n')
    return example

def bypass(c,src,group):
    local=group/'oracle'
    icon=src/'icon.rs'
    code=icon.read_text()
    c.write(icon,code[:code.index("/// The `icon(")]+(local/'iconpack.rs').read_text()+
            (local/'adapter/icon.rs').read_text()+code[code.index('#[cfg(test)]'):])
    params=src/'params.rs'
    code=params.read_text()
    assert 'const FORMA_PARAM_LINE: u32=536870912' in (group/'params.lsrk').read_text()
    assert 'pub const LINE: u32 = 1 << 29;' in code
    c.write(params,code[:code.index('impl Param {')]+code[code.index("/// Where a param"):code.index('impl Params {')]
            +code[code.index('/// No params:'):code.index("/// A component's name in its identity")]
            +(local/'parampack.rs').read_text()+(local/'adapter/params.rs').read_text()
            +code[code.index('#[cfg(test)]'):])
    fold=src/'fold.rs'
    code=fold.read_text()
    pack=(c.root/'values/oracle/qpack.rs').read_text().split('fn qlength(')[0]
    c.write(fold,code[:code.index("impl Half {")]+pack+(local/'colorpack.rs').read_text()+
            (local/'adapter/fold.rs').read_text())
    c.write(src/'color_fn.rs','// Color operations are part of the K fold interpreter.\n')
    return ['icon.rs','params.rs','fold.rs','color_fn.rs']

def stress(c,stock):
    src=(stock/'forma/src/icon.rs').read_text()
    reader=src[src.index('fn sources(value:'):src.index('/// A `theme` token')]
    work=c.work/'icon-stress'
    c.write(work/'main.rs','#![allow(dead_code)]\nmod k;\n'+reader+(c.root/'color/oracle/icon_stress.rs').read_text())
    c.write(work/'k.rs',(c.abi/'forma.rs').read_text())
    c.run('rustc','--edition=2021','-O','main.rs','-Lnative='+str(c.abi),'-lstatic=forma','-o','compare',cwd=work)
    count=int(c.run(work/'compare').strip())
    assert count>=1_000_000
    c.stage['stress']={'seed':87917,'icon_inputs':count}
    fold_stress(c,stock)

def fold_stress(c,stock):
    import shutil
    local=c.root/'color/oracle'
    src=stock/'forma/src'
    target=stock/'forma/examples/color_stress'
    if target.exists(): shutil.rmtree(target)
    shutil.copytree(src,target)
    lib=(src/'lib.rs').read_text().replace('mod bound;',(c.root/'values/oracle/depth.rs').read_text())
    wire=(local/'wire.rs').read_text().split('fn row(')[0]
    q=(c.root/'values/oracle/qpack.rs').read_text().split('fn qlength(')[0]
    tests=(local/'folding.rs').read_text().split('fn folds()')[0]
    stress=(local/'fold_stress.rs').read_text()
    c.write(target/'main.rs',lib+'\nextern crate color_k as k;\nmod samples {\n'+wire+q+(local/'colorpack.rs').read_text()+tests+stress+'}\nfn main(){samples::stress()}\n')
    bindings=c.abi/'libcolor_k.rlib'
    c.run('rustc','--edition=2021','-O','--crate-name','color_k','--crate-type','rlib',
          c.abi/'forma.rs','-o',bindings)
    c.cargo(stock,'rustc','-p','exact-forma','--example','color_stress','--',
            '--extern','color_k='+str(bindings),'-Lnative='+str(c.abi),'-lstatic=forma')
    count=int(c.run(c.target_dir/'release/examples/color_stress').strip())
    assert count>=1_000_000,count
    c.stage.setdefault('stress',{}).update(fold_seed=5729,fold_inputs=count)
