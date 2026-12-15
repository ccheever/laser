import re
def prepare(c,stock):
    import json
    group=c.root/'values'
    face=(stock/'forma/src/typeface.rs').read_text().split('#[cfg(test)]')[1]
    vectors=[json.loads(s) for s in (group/'oracle/face-cases.txt').read_text().splitlines()]+['','a\u2003b','10px\t\tNew\t  Roman']
    for sample in re.findall(r'"(?:[^"\\]|\\.)*"',face):
        vectors.append(json.loads(sample))
    c.write(stock/'forma/examples/inputs/face_cases.rs','BTreeSet::from(['+','.join(json.dumps(x,ensure_ascii=False)+'.to_string()' for x in sorted(set(vectors)))+'])')
    text=(stock/'forma/src/css.rs').read_text().split('#[cfg(test)]')[1]
    cases=re.findall(r'parse\(("(?:[^"\\]|\\.)*")\)',text)
    assert len(cases)==4
    parity=(stock/'forma/tests/it/parity.rs').read_text()
    literals=re.findall(r'"[^"]*"',parity.split('const LITERALS:')[1].split('= &[')[1].split('];')[0])
    assert len(literals)==24 and 'EASE' in parity and 'Step-End' in parity
    cases.extend(literals+['"EASE"','"Step-End"'])
    c.write(stock/'forma/examples/inputs/css_cases.rs','BTreeSet::from(['+','.join(x+'.to_string()' for x in cases)+'])')

def bypass(c, src, group):
    path = src/'css.rs'
    original=path.read_text()
    head=original[:original.index("/// `what`")]
    k=(group/'css.lsrk').read_text()
    for key in ('BYTES','DEPTH'):
        limit=re.search(r'FORMA_VALUE_'+key+r': u32=(\d+)',k)[1]
        assert f'MAX_VALUE_{key}: usize = {limit};' in head
    c.write(path,head+(group/'oracle/adapter/css.rs').read_text()+original[original.index('#[cfg(test)]'):])
    c.write(src/'motion.rs',(group/'oracle/adapter/motion.rs').read_text())
    def adapt(file, adapter, first, stop):
        path=src/file
        orig=path.read_text()
        impl=(group/'oracle/adapter'/adapter).read_text()
        c.write(path,orig[:orig.index(first)]+impl+'\n'+orig[orig.index(stop):])
    path=src/'typeface.rs'
    orig=path.read_text()
    c.write(path,orig[:orig.index('impl Type {')]+(group/'oracle/facepack.rs').read_text()+
        (group/'oracle/adapter/typeface.rs').read_text()+'\n/// Compiled font stack names.\n'+
        (group/'oracle/adapter/family.rs').read_text()+orig[orig.index('#[cfg(test)]'):])
    path=src/'shadow.rs'
    orig=path.read_text()
    c.write(path,orig[:orig.index("/// Why a relative")]+orig[orig.index("/// One folded shadow"):orig.index("impl ShadowLength {")]
            +orig[orig.index("/// A folded shadow row"):orig.index("impl Shadows {")]
            +(group/'oracle/qpack.rs').read_text()+(group/'oracle/shadowpack.rs').read_text()
            +(group/'oracle/adapter/shadow.rs').read_text()+orig[orig.index("#[cfg(test)]"):])
    path=src/'measure.rs'
    orig=path.read_text()
    c.write(path,orig[:orig.index("impl Kind {")]+(group/'oracle/adapter/measure.rs').read_text()
            +orig[orig.index("/// A folded length"):orig.index("impl Length {")]
            +orig[orig.index("/// A folded token value"):orig.index("impl Value {")]
            +(group/'oracle/valuepack.rs').read_text()+(group/'oracle/adapter/value.rs').read_text()
            +(group/'oracle/qpack.rs').read_text()+(group/'oracle/adapter/evaluate.rs').read_text())
    path=src/'residual.rs'
    orig=path.read_text()
    assert "const FORMA_ATOMS: u32=256" in (group/'residual.lsrk').read_text()
    assert "MAX_RESIDUAL_ATOMS: usize = 256" in orig
    c.write(path,orig[:orig.index("impl Residual {")]+(group/'oracle/packet.rs').read_text()
            +(group/'oracle/adapter/residual.rs').read_text()+orig[orig.index("#[cfg(test)]"):])
    return ['css.rs','motion.rs','residual.rs','typeface.rs','shadow.rs','measure.rs']

def instrument(c,dst,example):
    local=c.root/'values/oracle'
    c.write(dst.parent/'inputs/shadows.txt',(local/'shadows.txt').read_text())
    shadow=dst/'shadow.rs'
    code=shadow.read_text()
    for source,proxy in [('for item in items {','for item in items { crate::samples::next_shadow_item();'),
                         ('fold::color_item(item, names)','crate::samples::color_proxy(item,names)'),
                         ('crate::measure::length(std::slice','crate::samples::length_proxy(std::slice')]:
        assert code.count(source)==1
        code=code.replace(source,proxy)
    c.write(shadow,code)
    c.write(dst.parent/'inputs/math.txt',(local/'math.txt').read_text())
    c.write(dst/'residual.rs',(dst/'residual.rs').read_text()+
            '\npub(crate) fn forma_packet(r:&Residual)->Vec<u8>{crate::samples::to_packet(r)}\n')
    return example.replace('mod bound;',(local/'depth.rs').read_text())

def stress(c,stock):
    local=c.root/'values/oracle'
    src=stock/'forma/src'
    lib=(src/'lib.rs').read_text()
    reader=(local/'values.rs').read_text()
    program='#![allow(dead_code,unused_imports)]\nmod k;\nmod css;\nmod lex;\n'
    program+=lib[lib.index('/// A refusal, at a line'):lib.index('impl std::fmt::Display for Diagnostic')]
    program+=reader[reader.index('use css::Item;'):reader.index('fn row(')]
    program+=reader[reader.index('fn tag('):reader.index('pub(super) fn harvest()')]
    program+=(local/'stress.rs').read_text()
    work=stock/'forma/examples/css_stress'
    c.write(work/'main.rs',program)
    c.write(work/'k.rs',(c.abi/'forma.rs').read_text())
    for path in ('lex.rs','css.rs'):
        c.write(work/path,(src/path).read_text())
    c.cargo(stock,'rustc','-p','exact-forma','--example','css_stress','--',
            '-Lnative='+str(c.abi),'-lstatic=forma')
    count=int(c.run(c.target_dir/'release/examples/css_stress').strip())
    assert count>=1_000_000
    c.stage['stress']={'seed':6907,'css_inputs':count}
