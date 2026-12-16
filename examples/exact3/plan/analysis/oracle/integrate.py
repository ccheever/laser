"""Generate ABI declarations in scratch. No Rust analysis implementation
is copied. The same test modules and dependent sources run unchanged."""
import json,re,shutil,hashlib
from pathlib import Path

def consts(src):
    text='\n'.join(p.read_text() for p in src.glob('*.lsrk'))
    return dict(re.findall(r'^const PA_(\w+): [^=]+=b?"?([^"\n]*)',text,re.M))

def rom(data,prefix,entries):
    out=[]
    for key in entries.split():
        name=prefix+key
        val=data[name]
        if key=='SOURCE':
            out.append(f'pub const SOURCE:&str="{val}";')
        elif key in ('MAX_BYTES','TIMER_FIRE_LIMIT','ALL'):
            ty='u8' if key=='ALL' else 'usize'
            out.append(f'pub const {key}:{ty}={val};')
        else:
            words=val.split('|')
            array=name in ('WORDS','ORIENTATIONS','DELIVERY_FIELDS','PAGE_GPU_TIERS','PAGE_NAVIGATION_TYPES')
            kind=f'[&str;{len(words)}]' if array else '&[&str]'
            out.append(f'pub const {key}:{kind}='+('' if array else '&')+json.dumps(words)+';')
    return '\n'.join(out)+'\n'

def devices(data,defs):
    fields=re.findall(r'    pub (\w+): (.*),',defs.split('pub struct DeviceGrant')[0])
    rows=[]
    for row in data['DEVICES'].split('~'):
        values=[]
        parts=row.split('|')
        assert len(parts)==len(fields)
        for (k,t),v in zip(fields,parts):
            if t=='bool': expr=v
            elif t.startswith('Option'): expr='Some('+json.dumps(v)+')' if v else 'None'
            elif k=='ios_entitlement_values':
                if v:
                    key,*entries=v.split(';')
                    expr='&[('+json.dumps(key)+',&'+json.dumps(entries)+')]'
                else: expr='&[]'
            elif '[' in t: expr='&'+json.dumps(v.split(';') if v else [])
            else: expr=json.dumps(v)
            values.append(k+':'+expr)
        rows.append('Device{'+','.join(values)+'}')
    return 'pub const DEVICES:&[Device]=&[\n'+',\n'.join(rows)+'\n];\n'

def enums(defs,src):
    out=[]
    for k,i in [('Posture',16),('Update',23),('DisplayMode',15),('Pointer',19),('Hover',20),('Gamut',13),('Contrast',11)]:
        items=re.findall(r'^    (\w+)(?: = \d+)?,',defs.split('pub enum '+k+' {')[1].split('}')[0],re.M)
        out.append('const '+k.upper()+'S:&['+k+']=&['+','.join(k+'::'+x for x in items)+'];')
        out.append(f"impl {k}{{pub fn keyword(self)->&'static str{{keyword({i},self as u8)}}}}")
    words=sorted(set(x for row in re.findall(r'b"([a-z0-9|\-]+)"',(src/'viewport.lsrk').read_text()) for x in row.split('|')))
    out.append('const KEYWORDS:&[&str]=&'+json.dumps(words)+';')
    return '\n'.join(out)+'\n'

def instrument(name,code,entries):
    """Wrap public methods and Default before adding original test modules."""
    pattern=r'\b(?:pub fn (\w+)|fn (default))\b[^{]*\{'
    for i,m in reversed(list(enumerate(re.finditer(pattern,code)))):
        label=f'{name}::{m[1] or m[2]}:{i}'
        entries.append(label)
        depth=1
        end=m.end()
        while depth:
            depth+=(code[end]=='{')-(code[end]=='}')
            end+=1
        code=(code[:m.end()]+'crate::audited("'+label+'", || {'+
              code[m.end():end-1]+'})'+code[end-1:])
    return code

def generate(root,src,work,evidence):
    adapter=src/'oracle/adapter'
    rust=root/'plan/analysis/src'
    data=consts(src)
    data['SURFACE_MAX_BYTES']=re.search(r'SEAM_MAX_HOST_WORK_BYTES: u64=(\d+)',(src/'vendor/data/seam/request.lsrk').read_text())[1]
    page=(src/'vendor/plan/page.lsrk').read_text()
    for key,words in re.findall(r'const PLAN_(PAGE_\w+): Slice\[u8\]=b"([^"]+)"',page):
        data[key]=words.removesuffix(r'\x00').replace(r'\x00','|')
    for name in ['facts','delivery_wire','tool_wire','read_wire','plan']:
        shutil.copy(adapter/(name+'.rs'),work/('wire.rs' if name=='plan' else name+'.rs'))
    for name,pre,keys in [('timer','','TIMER_FIRE_LIMIT'),('orientation','','ALL WORDS ORIENTATIONS'),('midi','MIDI_','SOURCE FIELDS PORT_FIELDS SENT_FIELDS'),('transport','TRANSPORT_','SOURCE FIELDS')]:
        (work/(name+'_rom.rs')).write_text(rom(data,pre,keys))
    const={'canvas_performance':('CANVAS_','SOURCE MAX_BYTES NUMBERS STRINGS'),
        'surface_record':('SURFACE_','SOURCE MAX_BYTES HOST_FIELDS'),
        'page':('PAGE_','SOURCE FIELDS GPU_TIERS NAVIGATION_TYPES'),
        'delivery':('DELIVERY_','SOURCE FIELDS'),'viewport':('VIEWPORT_','SOURCE FIELDS')}
    evidence['inline_tests']={}
    evidence['entries']=[]
    for path in sorted(rust.glob('*.rs')):
        name=path.stem
        original=path.read_text()
        start=original.find('#[cfg(test)]\nmod tests')
        tests=original[start:] if start>=0 else ''
        if tests:
            evidence['inline_tests'][name]=dict(count=tests.count('#[test]'),sha256=hashlib.sha256(tests.encode()).hexdigest())
        if name=='tools':
            (work/'test_tools.rs').write_text(tests)
            continue
        if name=='rows': continue
        if name=='page': original=(root/'plan/src/page.rs').read_text()
        defs=''
        for m in re.finditer(r'^#\[derive\([^\n]+\n(?:#\[repr[^\n]*\n)?pub (?:struct|enum) (\w+)[^\n]*\{\n.*?^\}',original,re.M|re.S):
            assert 'fn ' not in m[0] and 'impl ' not in m[0]
            if m[1]!='Reads' : defs+=m[0]+'\n'
        if name=='device': defs+=devices(data,defs)
        if name=='viewport':
            defs+='#[derive(Debug,Clone,Copy,PartialEq,Eq)] pub struct InvalidViewport;\n'
            defs+=enums(defs,src)
        if name in const: defs+=rom(data,*const[name])
        if name=='delivery':
            refusal=re.search(r'b"(this is a compatibility[^"]+)"',(src/'delivery.lsrk').read_text())[1]
            defs+='pub(crate) const REFUSAL:&str='+json.dumps(refusal)+';\n'
        code=defs+(adapter/path.name).read_text()
        assert 'Deserialize' not in code and 'Serialize' not in code
        code=instrument(name,code,evidence['entries'])
        if name=='lib': code+='\n'+(src/'oracle/guard.rs').read_text()
        (work/path.name).write_text(code+'\n'+tests)

def overflow(root,src,libs,flags,run,evidence,rustc,deps):
    # Set rustc and the K binding from the same switch. Exercise the
    # non-default pairs in addition to the normal debug/release runs.
    evidence['overflow']={}
    for checked,debug in [('yes','no'),('no','yes')]:
        options=['-Coverflow-checks='+checked,'-Cdebug-assertions='+debug]
        def observe(name,path,extra):
            target='lib'+name+'.rlib'
            run(3,rustc,'--edition=2021','--crate-name','exact_plan_analysis',path,
                '--crate-type=rlib',*options,*extra,*flags(libs,deps+' exact_num'),'-o',target)
            run(3,rustc,'--edition=2021',src/'oracle/overflow.rs','-L.',*options,
                *flags(dict(libs,exact_plan_analysis=target),'exact_plan_analysis'),'-o',name)
            return run(3,'./'+name)
        stock=observe('stock_grid',root/'plan/analysis/src/lib.rs',[])
        extra=['-L.','-lstatic=integrated']+(['--cfg','pa_overflow_checks'] if checked=='yes' else [])
        assert observe('adapted_grid','lib.rs',extra)==stock
        evidence['overflow'][checked]=stock.splitlines()
    assert evidence['overflow']['yes']!=evidence['overflow']['no']

def integrate(root,src,work,libs,flags,run,evidence,rustc,release):
    from wasm_exports import prepare
    prepare(src/'oracle',work,evidence)
    generate(root,src,work,evidence)
    assert (work/'delivery.rs').read_text().count('include!("authority.rs");')==1
    deps='exact_plan exact_data_seam exact_js_value serde_json'
    overflow(root,src,libs,flags,run,evidence,rustc,deps)
    args=[rustc,'--edition=2021','-Coverflow-checks=yes','--cfg','pa_overflow_checks','--crate-name','exact_plan_analysis','lib.rs','-L.','-lstatic=integrated',*flags(libs,deps)]
    run(3,*args,'--test','-o','analysis_tests')
    rejected=set()
    discards=set()
    def probe(out):
        rejected.update(re.findall(r'^REJECTED_BYPASS (\S+)$',out,re.M))
        discards.update(re.findall(r'^REJECTED_DISCARD (\S+)$',out,re.M))
        return re.sub(r'^REJECTED_(?:BYPASS|DISCARD) \S+\n','',out,flags=re.M)
    run(3,*args,'--cfg','feature="dev-authority"','--cfg','pa_probe','--crate-type=rlib','-o','libexact_plan_analysis.rlib')
    def boundaries(name):
        run(3,rustc,'--edition=2021',src/'oracle/boundaries.rs','-L.',*flags(libs,'exact_plan exact_plan_analysis'),'-o',name)
        return run(3,'./'+name)
    expected=boundaries('stock_limits')
    libs['exact_plan_analysis']=str(work/'libexact_plan_analysis.rlib')
    got=probe(boundaries('adapted_limits'))
    assert got==expected,(got,expected)
    evidence['boundary_cases']=len(got.splitlines())
    helpers=root/'plan/kernel-helpers/src/lib.rs'
    hargs=[rustc,'--edition=2021','--crate-name','exact_plan_kernel_helpers',helpers,
        '-L.',*flags(libs,'exact_plan exact_plan_analysis exact_data_seam exact_core_eval exact_grants exact_kernel_style exact_motion exact_num serde_json sha2')]
    run(3,*hargs,'--test','-o','dependent_tests')
    stock=run(3,'cargo','test','--offline','--locked','-p','exact-plan-analysis','-p','exact-plan-kernel-helpers',cwd=root)
    cases=lambda t:sorted(re.findall(r'^test (\S+) \.\.\. ok$',t,re.M))
    actual=[]
    for target in ['analysis_tests','dependent_tests']:
        out=run(3,'./'+target)
        got=cases(out)
        if target=='analysis_tests':
            got.remove('capacity_reaches_binding_limit')
            evidence['capacity_test']=True
        actual+=got
        evidence[target]=len(got)
        print(target,len(got),flush=True)
    assert actual and sorted(actual)==cases(stock)
    evidence['stock_tests']=len(cases(stock))
    run(3,*hargs,'--crate-type=rlib','-o','libexact_plan_kernel_helpers.rlib')
    libs['exact_plan_kernel_helpers']=str(work/'libexact_plan_kernel_helpers.rlib')
    run(3,rustc,'--edition=2021',src/'oracle/wake.rs','-L.',*flags(libs,'exact_plan exact_plan_analysis exact_plan_kernel_helpers'),'-o','wake')
    probe(run(3,'./wake'))
    evidence['wake']=1
    # Replay every richer oracle case through the Rust-facing interfaces.
    adapted=work/'adapted'
    adapted.mkdir(exist_ok=True)
    opt=[rustc,'--edition=2021','-Copt-level=3','-Cpanic=abort','-L.']
    rlib=[*opt,'-Coverflow-checks=no','lib.rs','-lstatic=integrated','--crate-type=rlib',
          '--cfg','feature="dev-authority"',*flags(release,deps)]
    run(3,*rlib,'--crate-name','adapted','--cfg','pa_probe','-o','libadapted.rlib')
    linked=dict(release,exact_plan_analysis=str(work/'libadapted.rlib'))
    run(3,*opt,src/'oracle/main.rs',*flags(linked,deps+' exact_plan_analysis'),'-o','bridge')
    probe(run(3,work/'bridge',cwd=adapted))
    def constants(target,table):
        run(3,*opt,src/'oracle/const.rs',*flags(table,'exact_plan_analysis'),'-o',target)
        return run(3,'./'+target)
    # The same adapter library supplies const expressions and runtime calls.
    evidence['const_api']=constants('stock_const',release)
    assert constants('adapted_const',linked)==evidence['const_api']
    # Poison the exported bodies, then check both normal and bypassed
    # copies of the exact methods in each link configuration.
    for link,extra in [('production',[]),('linked',['--cfg','feature="dev-authority"'])]:
        shutil.copy(src/'oracle/check_scalar.rs',work/'check_scalar.rs')
        run(3,rustc,'--edition=2021','-Copt-level=3','check_scalar.rs',*extra,'-o','scalar')
        direct=run(3,'node',src/'oracle/check_scalar.js','integrated' if extra else 'production')
        assert run(3,'./scalar')==direct
        evidence.setdefault('scalar_checks',{})[link]=len(direct.splitlines())
        target='trap/'+link
        run(3,rustc,'--edition=2021','-Copt-level=3','trap/main.rs',*extra,'-o',target)
        output=run(3,'./'+target)
        seen=re.findall(r'^REJECTED_BYPASS (\S+)$',output,re.M)
        assert sorted(seen)==sorted('delivery::'+fn for fn in
            re.findall(r'pub const fn (\w+)',(work/'authority.rs').read_text())
            if extra or fn!='development_linked')
        assert sorted(re.findall(r'^REJECTED_DISCARD (\S+)$',output,re.M))==sorted(seen)
        evidence.setdefault('const_probes',{})[link]=seen
        if extra: evidence['entries'].extend(seen)
        probe(output)
    evidence['discard']=sorted(discards)
    assert discards==set(evidence['entries']), set(evidence['entries'])^discards
    evidence['bypass']=sorted(rejected)
    assert rejected and rejected==set(evidence['entries']), set(evidence['entries'])^rejected
    run(3,rustc,'--edition=2021',src/'oracle/panics.rs','-L.',*flags(libs,'exact_plan exact_plan_analysis'),'-o','adapted_panics')
    run(3,work/'adapted_panics',cwd=adapted)
    for expected in sorted((src/'oracle').glob('*.panic')):
        assert (adapted/expected.name).read_bytes()==expected.read_bytes(),expected
        evidence.setdefault('panic_replay',[]).append(expected.stem)
    for expected in sorted((src/'oracle').glob('*.bin')):
        got=adapted/expected.name
        assert got.read_bytes()==expected.read_bytes(),expected
        evidence.setdefault('integrated_replay',[]).append(expected.stem)
    run(3,*opt,src/'oracle/generated.rs',*flags(release,deps+' exact_plan_analysis'),
        '--extern','adapted=libadapted.rlib','-o','generated')
    generated=probe(run(3,'./generated'))
    print(generated,flush=True)
    evidence['generator']=generated.splitlines()
    assert int(re.search(r'^rounds (\d+)$',generated,re.M)[1])>=1_000_000
