from pathlib import Path
import re,json

def cases(c,stock,name,values):
    text='BTreeSet::from(['+','.join(json.dumps(s,ensure_ascii=False)+'.to_owned()' for s in sorted(set(values)))+'])'
    c.write(stock/'forma/examples/inputs'/f'{name}.rs',text)

def prepare(c,stock):
    local=c.root/'color/oracle'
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
    p=dst/'icon.rs'
    c.write(p,p.read_text()+'\npub(crate) fn source_probe(s:&str)->Result<[Option<String>;3],String>{sources(s)}\n')
    return example

def bypass(c,src,group):
    local=group/'oracle'
    icon=src/'icon.rs'
    code=icon.read_text()
    c.write(icon,code[:code.index("/// The `icon(")]+(local/'iconpack.rs').read_text()+
            (local/'adapter/icon.rs').read_text()+code[code.index('#[cfg(test)]'):])
    return ['icon.rs']
