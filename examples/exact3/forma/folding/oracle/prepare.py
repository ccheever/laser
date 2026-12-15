from pathlib import Path
import re,json

folder=Path("folding/oracle")
def packet():
    design=Path('check/oracle/design.rs').read_text()
    return design.replace('vec![0;48]','vec![0;72]')+(folder/'packet.rs').read_text()

def prepare(c,stock):
    # Only the oracle example uses the portable math dependency.
    m=stock/'forma/Cargo.toml'
    if 'libm = ' not in m.read_text():
        c.write(m,m.read_text()+'\nlibm = "=0.2.16"\n')
        lock=stock/'Cargo.lock'
        blocks=lock.read_text().split('[[package]]')
        for i,b in enumerate(blocks):
            if b.startswith('\nname = "exact-forma"'):
                blocks[i]=b.replace(' "libc",',' "libc",\n "libm",')
        c.write(lock,'[[package]]'.join(blocks))

def instrument(c,dst,example):
    c.write(dst/'folding_wire.rs',packet())
    f=dst/'fold.rs'
    c.write(f,f.read_text()+'\n'+Path('color/oracle/colorpack.rs').read_text().replace('fn cfold(', 'pub(crate) fn pack_check(').split('fn cname(')[0])
    ratio=example[example.index('pub fn ratio('):example.index('/// Whether an `exports`')]
    portable=ratio.replace('((v + 0.055) / 1.055).powf(2.4)','libm::pow((v + 0.055) / 1.055, 2.4)')
    assert portable!=ratio
    example=example.replace(ratio,ratio.replace('pub fn ratio(', 'fn platform_ratio(')+'/// Ratio with portable power.\n'+portable)
    return example.replace('mod samples {','mod folding_wire;\nmod samples {')

def stress(c,stock):
    c.stage['platform_ratio']=json.loads((stock/'forma/ratio.json').read_text())
    target=c.work/'integrated'
    prepare(c,target)
    source=(stock/'forma/examples/folding/main.rs').read_text()
    start=source.index('fn platform_ratio(')
    end=source.index('/// Whether an `exports`')
    portable=source[start:end].replace('pub fn ratio(', 'fn portable_ratio(')
    c.write(target/'forma/examples/ratios.rs',portable+(folder/'stress.rs').read_text())
    raw=c.cargo(target,'run','-p','exact-forma','--example','ratios',env={'FORMA_ABI':str(c.abi)})
    c.stage['differential']=json.loads(raw)
    assert c.stage['differential']['inputs']==1000000
    outputs=[]
    for checkout in (stock,target):
        c.write(checkout/'forma/examples/generated.rs',(folder/'generated.rs').read_text())
        env={'FORMA_ABI':str(c.abi)} if checkout==target else {}
        rows=c.cargo(checkout,'run','-p','exact-forma','--example','generated',env=env)
        outputs.append(rows.splitlines())
    a,b=outputs
    assert len(a)==len(b)==2400
    for i,(original,actual) in enumerate(zip(a,b)):
        assert original==actual,(i,original,actual)
    count=sum(' Ok(' in x for x in a)
    assert 0<count<len(a)
    c.stage['generated_designs']=dict(seed=4691,accepted=count,refused=len(a)-count)
    detours(c,stock,target)

def bypass(c,src,group):
    local=group/'oracle/adapter'
    lib=src/'lib.rs'
    body=lib.read_text()
    head=body[:body.index('impl Diagnostic {')]
    head+=body[body.index('/// A colour role'):body.index('impl Vocab {')]
    head+=body[body.index('/// A checked, folded design.'):body.index('/// Whether `text`')]
    head+='mod folding_wire;\n'
    c.write(src/'folding_wire.rs',packet())
    f=src/'check_wire.rs'
    c.write(f,f.read_text().replace('IDS:&[&str]=&["",','IDS:&[&str]=&["","forma-base-kind","forma-type-fixed","forma-contrast",'))
    for rust,kname,ty,path in [('TEXT_CONTRAST','FORMA_TEXT_CONTRAST','f64','contrast'),('FORMAT','FORMA_FORMAT','u32','ir')]:
        number=re.search(r'const '+kname+': '+ty+'=([0-9.]+)',(group/(path+'.lsrk')).read_text())[1]
        declaration='pub const '+rust+': '+ty+' = '+number+';'
        assert declaration in (src/('lib.rs' if path=='contrast' else 'ir.rs')).read_text()
        constant='/// K schema constant.\n'+declaration+'\n'
        if path=='contrast':head+=constant
        else:c.write(src/'ir.rs',constant+(local/'ir.rs').read_text())
    c.write(lib,head+(local/'public.rs').read_text()+(local/'pipeline.rs').read_text())
    return ['lib.rs','ir.rs']

def detours(c,stock,target):
    # Following all unmodified suites, use an instrumented binding in
    # scratch only. One early default return at a time, no changes to K.
    source=(folder/'bypass.rs').read_text()
    for d in [stock,target]:
        c.write(d/'forma/examples/detours.rs',source)
    args=('-p','exact-forma','--example','detours')
    oracle=c.cargo(stock,'run',*args)
    binding=target/'laser-forma/src/lib.rs'
    raw=binding.read_text()
    hooks=raw
    functions=[]
    for p in sorted(folder.parent.glob('*.lsrk')):
        for name in re.findall(r'(?m)^pub fn (\w+)\(',p.read_text()):
            functions.append(name)
            hook='    if std::env::var("FORMA_SKIP").as_deref()==Ok("'+name+'"){return Ok(Default::default())}\n'
            # Cache hits are identical by design. Observe requests for
            # fresh folds in addition to comparing the public value.
            if name=='forma_check_design':
                hook+='    if phase==0{println!("!request")}\n'
            pattern=r'(?m)^pub fn '+name+r'\(.*\{\n'
            hooks,n=re.subn(pattern,lambda m:m[0]+hook,hooks)
            assert n==1
    c.write(binding,hooks)
    try:
        env={'FORMA_ABI':str(c.abi),'FORMA_SKIP':''}
        output=c.cargo(target,'run',*args,env=env)
        assert output.replace('!request\n','')==oracle
        binary=Path(c.target_dir)/'integrated/release/examples/detours'
        assert binary.is_file()
        detected={}
        for fn in functions:
            try:
                mutant=c.run(binary,cwd=target,env={'FORMA_SKIP':fn})
            except RuntimeError as failure:
                assert 'panicked at' in str(failure),str(failure)
                detected[fn]='refused'
            else:
                assert mutant!=output,fn
                detected[fn]='request count' if mutant.replace('!request\n','')==oracle else 'output'
        c.stage['skipped_bindings']=detected
    finally:
        c.write(binding,raw)
