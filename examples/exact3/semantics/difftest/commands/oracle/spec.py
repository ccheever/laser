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
        if a:
            for n in entries:
                at=body.index('{',body.index('fn '+n+'('))+1
                val='Err(String::new())' if n in ('corpus','verify') else 'Default::default()'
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
    info.update(comparisons=dict.fromkeys(entries,count),bypasses=entries)

def replay(data,literal):
    code=[Path('commands/oracle/replay.lsrk').read_text()]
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
