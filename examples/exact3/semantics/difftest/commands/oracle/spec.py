from pathlib import Path
import re
import struct
header=Path('commands/imports').read_text()
providers=['compare/gate.lsrk']
def pieces(src):
    main=(src/'main.rs').read_text()
    quick=(src/'quick.rs').read_text()
    yield 'verify',main[main.index('    let mut file = None;',main.index('fn run_verify')):main.index('    contract_difftest::verify::run(')]
    yield 'corpus',quick[quick.index('    let corpus_dir ='):quick.index('\n}',quick.index('fn corpus_files('))]
    yield 'reproduce',quick[quick.index('    match name.split_once'):quick.index('\n}',quick.index('fn reproduce('))]

def adapter(name):
    return Path('commands/oracle',name+'.rs').read_text()

route='contract_difftest::dt_ffi::dt_cli_route(args.first().map_or(&[][..],|s|s.as_bytes())).unwrap()'
def routing(src):
    main=(src/'main.rs').read_text()
    labels=re.findall(r'^        (Some\(".*?"\)) =>',main,re.M)
    assert len(labels)==14,labels
    return labels

routes={'random':6,'numbers':7,'arith':8,'types':9,'lowering':10,'expansion':12}
show_expr='args.get(1).map(|s| s.parse::<u64>())'

def blocks(main):
    for name,tag in routes.items():
        fn=name if tag!=12 else 'expansion_with'
        start=main.index('    let mut seed: u64 = 1;',main.index('fn run_'+fn+'('))
        stop={6:'let size = gen::Size::default();',7:'leanrun::build()?;',8:'leanrun::build()?;',
              9:'contract_difftest::types::run',10:'let size = gen::Size::default();',
              12:'let mut cases: Vec<Case> = Vec::new();'}[tag]
        yield name,main[start:main.index('    '+stop,start)]

def base_block(quick):
    start=quick.index('    let mut base = None;')
    return quick[start:quick.index('    let started = Instant::now();',start)]

def extra(main,quick,adapted):
    body=''
    for name,stock in blocks(main):
        tag=routes[name]
        batch='batch' if tag in (6,10,12) else '0'
        paths='dirs' if tag==12 else 'Vec::new()'
        body+=f'pub fn {name}(args:&[String])->Result<(u64,usize,usize,Vec<PathBuf>),String>{{'
        body+=f'dt_trials({tag},args)' if adapted else stock+f'Ok((seed,count,{batch},{paths}))'
        body+='}\n'
    assert main.count('match '+show_expr+' {')==1
    body+='pub fn show(args:&[String])->Option<u64>{'
    body+=('dt_show(args)' if adapted else show_expr+'.and_then(Result::ok)')+'}\n'
    body+='pub fn base(args:&[String])->Result<Option<String>,String>{'
    body+=('dt_base(args)' if adapted else base_block(quick)+'Ok(base)')+'}\n'
    if adapted:
        body+=adapter('trials')+adapter('show')+adapter('base')
    return body

def install(src,lib):
    cargo=src.parent/'Cargo.toml'
    # Keep src/main.rs available for the source digest. Cargo would
    # discover it as a second binary and run its tests twice.
    manifest=cargo.read_text().replace('[package]', '[package]\nautobins = false')
    cargo.write_text(manifest.replace('path = "src/main.rs"','path = "dt_impl/main.rs"'))
    labels=routing(src)
    for name,old in list(pieces(src)):
        path=src/('main.rs' if name=='verify' else 'quick.rs')
        text=path.read_text().replace(old,adapter(name))
        if name=='verify':
            text=text.replace('match args.first().map(String::as_str)', 'match '+route)
            for i,label in enumerate(labels,1):
                text=text.replace('        '+label+' =>','        '+str(i)+' =>')
        path.write_text(text)
    main=(src/'main.rs').read_text()
    for name,block in blocks(main):
        tag=routes[name]
        batch='batch' if tag in (6,10,12) else '_'
        paths='dirs' if tag==12 else '_'
        assert main.count(block)==1
        main=main.replace(block,f'    let (seed,count,{batch},{paths})=dt_trials({tag},args)?;\n')
    assert main.count(show_expr)==main.count('Some(Ok(seed)) =>')==1
    main=main.replace(show_expr,'dt_show(&args)').replace('Some(Ok(seed)) =>','Some(seed) =>')
    (src/'main.rs').write_text(main+adapter('trials')+adapter('show'))
    quick=(src/'quick.rs').read_text()
    quick=quick.replace(base_block(quick),'    let base=dt_base(args)?;\n')
    (src/'quick.rs').write_text(quick+adapter('base'))
    return lib.replace('mod dt_ffi;', 'pub mod dt_ffi;')

def reference(run,work,src,dest,info):
    code=(dest/'probe.rs').read_text()
    main=(src/'main.rs').read_text()
    quick=(src/'quick.rs').read_text()
    verify=(src/'verify.rs').read_text()
    opts=verify[verify.index('pub struct Options'):verify.index('#[derive(Clone)]\nstruct Located')]
    code+='mod verify {#[derive(Debug,PartialEq)]\n'+opts+'}\n'
    code+=quick[quick.index('const AREAS'):quick.index('/// `difftest quick')]
    code+=main[main.index('const USAGE'):main.index('fn main()')]
    stock=dict(pieces(src))
    import substitute
    replacements={
        'route':'stock::route(args)',
        'verify':'stock::verify(args)',
        'corpus':'stock::corpus(root,semantics,watched)',
        'reproduce':'stock::reproduce(name)',
    }
    for entry in [*routes,'base','show']:
        replacements[entry]=f'stock::{entry}(args)'
    entries=list(replacements)
    for label in ('stock','adapt'):
        a=label=='adapt'
        body='mod '+label+' {use super::*;\n'
        dispatch='match args.first().map(String::as_str){'+''.join(
            f'{key}=>{i},' for i,key in enumerate(routing(src),1))+'_=>0}'
        body+='pub fn route(args:&[String])->u32 {'+(route if a else dispatch)+'}\n'
        body+='pub fn verify(args:&[String])->Result<(PathBuf,verify::Options),String>{'
        body+=(adapter('verify') if a else stock['verify'])+'\nOk((file,options))}\n'
        body+='pub fn corpus(root:&Path,semantics:&Path,watched:&[&String])->Result<Vec<PathBuf>,String>{'
        body+=(adapter('corpus') if a else stock['corpus'])+'}\n'
        body+='pub fn reproduce(name:&str)->String{'+(adapter('reproduce') if a else stock['reproduce'])+'}\n'
        body+=extra(main,quick,a)
        if a:
            for n in entries:
                at=body.index('{',body.index('fn '+n+'('))+1
                val='Err(String::new())' if n in ('corpus','verify','base',*routes) else 'Default::default()'
                body=body[:at]+f'if skip("{n}"){{return {val};}}'+body[at:]
        code+=body.replace('p.is_file()','present(&p)').replace('p.is_dir()','present(&p)')+'}\n'
    (work/'rng.rs').write_text((src/'rng.rs').read_text())
    (work/'main.rs').write_text(substitute.instrument(code,replacements))
    run('rustc','--edition=2021','-Cpanic=abort','-O',work/'main.rs','-L',work,'-l','static=unit','-o',work/'ref')
    for fault in entries: run(work/'ref',fault,reject=b'assertion `left == right` failed')
    substitute.check(run,work,entries,info)
    data,count=run(work/'ref').rsplit(b'COUNT ',1)
    count=int(count)
    assert count>=1000000
    (work/'vectors.txt').write_bytes(data)
    info.update(comparisons=dict.fromkeys(entries,count),bypasses=entries,narrow_numbers=count)

def replay(data,literal):
    code=[Path('commands/oracle',name+'.lsrk').read_text() for name in ('replay','trial_replay')]
    decode=lambda s:bytes.fromhex(s[1:])
    lit=lambda s:literal(decode(s))
    for i,line in enumerate(data):
        if i%7==0:
            if i: code.append('\treturn 0')
            code.append(f'pub fn test_dt_args_{i}() -> u32:')
        fields,_,args=line.partition('|')
        kind,*f=fields.split()
        if kind=='D': test=f'dt_cli_route(name: {lit(f[0])})=={f[1]}'
        elif kind=='P': test=f'dt_cmd_path(f: {lit(f[0])}, file: {lit(f[2])}, names: {lit(f[3])}, all: {f[1]})'
        elif kind=='R': test=f'dt_cmd_replay(name: {lit(f[0])}, want: {lit(f[1])})'
        elif kind=='S':
            test=f'dt_test_show(arg: {lit(f[0])}, ok: {f[1]}, want: {f[2]})'
        elif kind in ('T','B'):
            parts=list(map(decode,args.split()))
            raw=literal(b''.join(parts))
            lengths=literal(bytes(map(len,parts)))
            if kind=='T':
                tag,status,seed,count,batch,paths=f
                test=f'dt_test_trial(route: {tag}, argv: {raw}, counts: {lengths}, status: {status}, seed: {seed}, count: {count}, batch: {batch}, paths: {lit(paths)})'
            else:
                test=f'dt_test_base(argv: {raw}, counts: {lengths}, status: {f[0]}, has: {str(f[1]!="-").lower()}, want: {lit(f[1])})'
        else:
            assert kind in ('V','E')
            parts=list(map(decode,args.split()))
            raw=literal(b''.join(parts))
            lengths=literal(bytes(map(len,parts)))
            err=f[0] if kind=='E' else 0
            file,proof,t,r,w,s,seed,c=f if not err else ('x','-','false','false',0,0,'-',0)
            test=f'dt_cmd_args(argv: {raw}, counts: {lengths}, error: {err}, file: {lit(file)}, proof: {lit(proof)}, present: {str(proof!="-").lower()}, types: {t}, runner: {r}, walks: {w}, steps: {s}, seed: {seed if seed!="-" else 0}, confirm: {c}, has_seed: {str(seed!="-").lower()})'
        code.append(f'\tif not ({test}): return {i+1}')
    return '\n'.join(code)+'\n\treturn 0'


faults=[("if stop>first+1: end","if false: end"),('b"lowering-corpus"','b"lowering-Corpus"'),('b"--help"','b"--Help"'),
        ('v>0xfffffffffffffff','v>=0xfffffffffffffff'),('s[first]==43','s[first]==45'),
        ('d==16 or v','d!=16 or v'),('published.len<8','published.len<=8'),
        ('ends[i]<p or ends','ends[i]<=p or ends'),('if p!=text.len: return 6','if p==text.len: return 6'),
        ('config[0]!=0 or','config[0]==0 or'),('config[6]=2','config[6]=3'),
        ('field==1: return err|3','field==1: return err|4'),('config[7]=1','config[7]=0'),
        ('b".test.contract"): n-=5','b".test.contract"): n-=4'),('b"each"): return','b"Each"): return'),
        ('mask=mask|dt_quick_word','mask=dt_quick_word'),('c+=32','c+=31'),
        ('if mask==0: mask','if mask!=0: mask'),('p>=9 and name.eq_at','p>9 and name.eq_at'),
        ('b" --count 1"','b" --count 2"'),('name.len>=4 and name.eq_at','name.len>4 and name.eq_at')]

faults+=[
    ('job.len<5','job.len<4'),('op>2: return 8','op>=2: return 8'),
    ('route<6 or route>10','route<6 or route>11'),('pending>3: return 8','pending>=3: return 8'),
    ('job[2]=50','job[2]=51'),('job[1]=100000\n','job[1]=10000\n'),
    ('job[1]=1000000','job[1]=1000001'),('job[2]=25','job[2]=26'),('job[2]=32','job[2]=31'),
    ('job[4]==0: return 7','job[4]!=0: return 7'),('prefix==0 and number','prefix!=0 and number'),
    ('number[0]>4294967295: return 6\n\t\tjob','number[0]>=4294967295: return 6\n\t\tjob'),
    ('job[as_u32(pending)-1]','job[as_u32(pending)]'),('b"--batch"','b"--bAtch"'),
    ('arg.len==0 or arg[0]!=45','arg.len!=0 and arg[0]!=45'),
    ('edit dst: seed)==0','edit dst: seed)!=0'),('b"--base"','b"--bAse"'),
    ('if finish:\n\t\tif pending!=0','if finish:\n\t\tif pending==0'),
    ('pending=0\n\t\treturn 1','pending=0\n\t\treturn 0')]
