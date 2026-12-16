import csv, hashlib, json, os, platform, re, subprocess, sys, tempfile
from pathlib import Path

here = Path.cwd()
env = os.environ
target = Path(env['CARGO_TARGET_DIR'])
out = Path(tempfile.mkdtemp(prefix='st-',dir=target))
print(out, flush=True)
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
if mode not in ('check','bench','record','diff','measurements','k','replay'):
    raise SystemExit('unknown mode '+mode)
vectors_dir=out/'vectors' if mode=='record' else here/'oracle'
if mode=='record': vectors_dir.mkdir()
commands = []
root = Path(env.get('RUST_TREE','.')).resolve()
game = root/'game'
if platform.system()=='Darwin':
    # Apple ld understands the SDK's arm64e.x1 TAPI records.
    env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'

def timing_miss(code,output):
    # Retry only this one stock assertion, with both measured values
    # present. Any other test failure or build failure is terminal.
    return (code==101 and output.count('panicked at')==1
        and output.count('test result: FAILED.')==1
        and 'test result: FAILED. 0 passed; 1 failed;' in output
        and "thread 'checker_bars'" in output
        and '(bar 50 ms)' in output and '(bar 150 ms)' in output
        and 'assertion failed: lf < Duration::from_millis(50) && big < Duration::from_millis(150)' in output)

def run(*args, cwd=out, reject=False, trials=None):
    import time
    args = [str(x) for x in args]
    while True:
        p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        log = out/f'{len(commands)}.log'
        log.write_text(p.stdout)
        cmd = ' '.join(args).replace(laser,'laser').replace(str(out),'$OUT').replace(str(target),'$TARGET').replace(str(here),'$HERE').replace(str(root),'$RUST_TREE')
        commands.append(dict(command=cmd,exit=p.returncode))
        if trials is not None:
            trials.append(dict(exit=p.returncode,load=os.getloadavg(),log=log.name,
                bars=[s for s in p.stdout.splitlines() if '(bar ' in s]))
            if len(trials)<3 and timing_miss(p.returncode,p.stdout):
                print('retry checker_bars',trials[-1],file=sys.stderr,flush=True)
                time.sleep(5*len(trials))
                continue
        if bool(p.returncode) != reject:
            print(cmd,log,p.stdout[-2000:])
            raise SystemExit(1)
        return p.stdout

def sha(b):
    return hashlib.sha256(b).hexdigest()

def joined():
    from join import joined as assemble
    return assemble()

def literal(blob):
    return 'b"'+''.join('\\x%02x'%x for x in blob)+'"'

def test(source, reject=False, *, suite=None, directory=out):
    path = directory/'replay.lsrk'
    path.write_text(source+(tests if suite is None else suite))
    answer = json.loads(run(laser,'test',path,'--pilot-fuel','100000000','--native-timeout-ms','3600000','--json',reject=reject,cwd=directory))
    assert answer['test_report_version']==2 and not answer['entry_errors'],answer.get('entry_errors')
    assert len(answer['entries'])==1 and Path(answer['entries'][0]['path']).resolve()==path.resolve()
    entry=answer['entries'][0]
    assert entry['status']=='complete' and not entry['error'],entry
    expected=re.findall(r'(?m)^(?:pub )?fn (test_\w+)\(',path.read_text())
    assert expected and sorted(t['name'] for t in entry['tests'])==sorted(expected)
    assert all(t['status'] in ('passed','failed') for t in entry['tests'])
    assert answer['passed']+answer['failed']==len(expected) and not answer['fuel_exhausted']
    assert set(answer['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    if reject:
        assert answer['failed']>0 and not answer['ok'] and answer['failures']
    else:
        assert answer['ok'] and len(answer['arms'])==3 and answer['passed']>0
    return answer['failed' if reject else 'passed']

source=joined()
k=out/'st.lsrk'
k.write_text(source)
if mode!='replay':
    for dep in Path('vendor/game').rglob('*'):
        if not dep.is_file(): continue
        assert dep.read_bytes()==(here/'..'/dep.relative_to('vendor/game')).read_bytes(), dep
    refreshed=run('python3', here/'../../base/refresh.py',here/'vendor/base')
    latest=sorted((here/'../../base/snapshot').glob('[0-9][0-9][0-9]'))[-1]
    copies={}
    for dep in sorted(Path('vendor/base').rglob('*.lsrk')):
        data=dep.read_bytes()
        assert data==(latest/dep.relative_to('vendor/base')).read_bytes(),dep
        copies[str(dep)]=sha(data)
    assert copies
    print(refreshed.splitlines()[-1].replace(str(here),'$HERE'),file=sys.stderr,flush=True)
    vendors=dict(snapshot=latest.name,base=copies,game={str(p):sha(p.read_bytes())
        for p in sorted(Path('vendor/game').rglob('*')) if p.is_file()})
    native=json.loads(run(laser,'build',k,'--lean','--release','--emit-abi','abi','--static-lib','libst.a','--json'))
    assert native['ok'] and native['verification_mode']=='lean4'
    if mode!='bench':
        wasm=json.loads(run(laser,'build',k,'--lean','--release','--target=wasm32','-o','st.wasm','--json'))
        assert wasm['ok']
        paths=(here/'oracle/paths.hex').read_text()
        results=json.loads(run('node',here/'oracle/wasm.mjs'))
        wasm_paths=results['total']
        assert wasm_paths==len(paths.splitlines()) and wasm_paths>0
        assert results['answers_sha256']==sha(bytes.fromhex(paths))
        wasm_artifact=dict(host=platform.platform(),sha256=sha((out/'st.wasm').read_bytes()),
                           paths_sha256=results['answers_sha256'])
    if mode=='k': sys.exit(0)
    assert 'RUST_TREE' in env
    if mode=='measurements':
        from adapter.overlay import integrate
        integrate(here,out,root,run,env,timings=True)
        sys.exit(0)
    build=run('cargo','build','--offline','--locked','--release','--message-format=json','-p','exact-game-scene-text',cwd=game)
    dirs={Path(f).parent for l in build.splitlines() if l.startswith('{') for f in json.loads(l).get('filenames',[])}
    env['ST_ABI']=str(out/'abi/st.rs')
    env['ST_EDIT']=str(game/'scene-text/src/edit_tests.rs')
    src=game/'scene-text/src'
    lib=(src/'lib.rs').read_text()
    private=lib[lib.index('pub const VALUE_NESTING'):lib.index('/// What a check gives')]
    private+=lib[lib.index('/// A behaviour broken'):lib.index('/// Checks `files`')]
    private+='\n#[path='+json.dumps(str(src/'lex.rs'))+'] mod lex;\n'
    private+='\n#[path='+json.dumps(str(src/'parse.rs'))+'] mod parse;\n'
    edit=(src/'edit.rs').read_text()
    private+='mod edits { use crate::{parse::{alone,parse,Kind,Name,Value,V},lex::lex,Seed,Seeds};use crate::reference::{Diagnostic,canonical_path};use exact_game_core::authoring::Role;use std::fmt;\n'
    private+=edit[edit.index('type Files'):edit.index('/// Validates a path')]+edit[edit.index('pub(crate) fn splice'):edit.index('/// A tuning path')]+edit[edit.index('fn find(files:'):edit.index('/// Parsed rows')]+edit[edit.index('fn locate('):edit.index('#[cfg(test)]')]+'}\n'
    # Inside the reference edits module, share the exact result types.
    # The checker callback is unreachable in draft mode.
    driver=Path('oracle/adapter/find.rs').read_text()
    driver=driver[driver.index('pub(crate) fn splice('):driver.index('fn role(')]
    driver=driver.replace('crate::parse::place(', 'crate::grammar::decoded::place(')
    driver=driver.replace('scene::check(desc.unwrap(), &after, Seeds::default())','crate::reference::check(desc.unwrap(), &after)')
    private=private.rstrip()[:-1]+'''pub mod draft {
        use super::{Files,Refusal,Rewritten,Unwritable,refusal};
        use crate::{k as st_k,lex_limits::adapted::lex,reference::Desc,Seeds};
        fn alone(s:&str)->bool {crate::grammar::decoded::parsed_value(s).is_some()}
    '''+Path('oracle/adapter/edit.rs').read_text()+driver+'}}\n'
    private+='mod near {\n'+(src/'near.rs').read_text()+'\nimpl Near {pub fn balance(&self)->u64 { self.left.get() }} }\n'
    command=(src/'command.rs').read_text()
    private+='\nfn options(args:&[String])->u8{const USAGE:&str="";\n'+command[command.index('    let (mut out, mut looks'):command.index('    let (description, dir)')].replace('eprintln!("{USAGE}");','')+'0}\n'
    resident=(src/'resident.rs').read_text()
    private+='mod replies {use super::{q,reference::{Diagnostic,Pos}};pub '+resident[resident.index('fn diagnostics('):resident.index('/// Answers each request')]
    private+='pub fn baked(part:&[u8],digest:u64,description:u64,values:&str)->Result<String,String>{'+resident[resident.index('    let hex: String = part.iter()'):].replace('    let values = crate::inspect::values(desc, files);','').replace('desc.digest','description')+'}\n'
    private+='fn supplied(path:&str)->Option<std::io::Result<Vec<u8>>>{'+resident[resident.index('    let supplied = path.strip_prefix'):resident.index('    let bytes = match supplied')]+'supplied}\n'
    private+='use std::io::BufRead;use std::fmt::Write as _;\n'+resident[resident.index('struct Request'):resident.index('pub(crate) fn opt')]
    scene=(src/'scene.rs').read_text()
    walk=scene[scene.index('        let n = self.infos.len();'):scene.index('        for (i, u, chain) in found')]
    walk=walk.replace('chain(&names, to - from + 1)', 'chain(&names, to - from + 1), to-from+1')
    env['ST_BOUNDS']=str(out/'bounds.rs')
    fold=scene[scene.index('            let (mut depth, mut made'):scene.index('            self.infos[i].widest = widest;')]
    fold=fold[:fold.index('                    let message = format!')]+ 'indices.push(u as u32);'+fold[fold.index('                    refused = true;'):]
    ceiling=scene[scene.index('            if made > EXPANSION'):scene.index('                let message = format!',scene.index('            if made > EXPANSION'))]
    held=scene[scene.index('            let info = &mut self.infos[i];',scene.index('            if made > EXPANSION')):scene.index('                let message = format!',scene.index('            if held > PATHS_HELD'))]
    hold=scene[scene.index('    fn hold(&self, i:'):scene.index('    /// The chain of includes from part')]
    body='impl Check{fn reference(&mut self,i:usize)->([u64;6],Vec<u32>,bool,[u64;3]){let mut indices=vec![];let mut large=false;let mut excess=false;'+fold+ceiling+'large=true;refused=true;}'+held+'excess=true;self.infos[i].refused=true;}let h=self.hold(i);([depth as u64,made,refused as u64,widest.map_or(u32::MAX as u64,|x|x as u64),self.visits.get(),large as u64],indices,excess,[held-self.held,h,self.held.saturating_add(h)])}'+hold+'}'
    (out/'bounds.rs').write_text(body)
    env['ST_CYCLES']=str(out/'cycles.rs')
    (out/'cycles.rs').write_text('impl Graph {fn original(&self)->(Vec<usize>,Vec<(usize,usize,String,usize)>) {\n'+walk+'(post,found)}}')
    private+=scene[scene.index('fn chain(names:'):]
    bake=(src/'bake.rs').read_text()
    private+='use std::collections::HashMap;use reference::CheckedPart;\n'+bake[bake.index('fn emitting('):bake.index("impl<'a> Baker<'a>")]
    value=(src/'value.rs').read_text()
    private+=value[value.index('pub(crate) fn digits('):value.index('/// Why an integer')]
    color=value[value.index('    fn color('):value.index('    /// `turn(z,')]
    condition=color.split('(V::Color(hex), Node::Leaf(1)) if ')[1].split(' => hex')[0]
    private+='fn color_reference(hex:&str,n:u32,leaf:bool,force:bool)->(i64,Vec<u8>){let n=if force{4}else{n};if !leaf || !('+condition+'){return (-(n as i64),vec![])}'+color[color.index('        let byte ='):color.index('                self.put')]+ '(n as i64,b)},Err(_)=>(-1,vec![])}}'
    desc=(src/'desc.rs').read_text()
    env['ST_SHAPE']=str(out/'shape.rs')
    (out/'shape.rs').write_text("impl View<'_>{"+desc[desc.index('    pub fn node('):desc.index('    pub fn hz(')]+"} impl Calc<'_>{"+bake[bake.index('    fn shape_size('):bake.index('    fn record_id(')]+"}")
    private+='use exact_game_core::authoring::{Node,Description};\n'+desc[desc.index("fn well_formed"):desc.index("impl Desc {")]
    with (out/'shape.rs').open('a') as f:
        f.write("impl View<'_>{"+desc[desc.index('    pub fn type_name('):desc.index('    /// Fields as')]+desc[desc.index('    pub fn fills('):desc.index('\n}\n\n/// Under the seed')]+"}\n")
        f.write("struct KView<'a>(&'a View<'a>); impl KView<'_>{fn node(&self,i:u32)->&Node{self.0.node(i)}"+Path('oracle/adapter/type.rs').read_text()+Path('oracle/adapter/fit.rs').read_text()+"}\n")
    render=(src/'describe.rs').read_text()
    # Compare the original recursive JSON renderer on every well-formed graph.
    with (out/'shape.rs').open('a') as f:
        fmt=render[render.index('fn shape(desc:'):render.index('/// The textual record')]
        f.write("use crate::q;\n"+fmt.replace('&Desc,',"&View<'_>,"))
        display=Path('oracle/adapter/display.rs').read_text()
        f.write(display.replace('fn shape(desc: &Desc,',"fn display(desc: &View<'_>,"))
        f.write("use crate::opt;\n"+render[render.index('fn hints('):render.index('pub(crate) fn fields(')].replace('&Desc,',"&View<'_>,"))
        block=render[render.rindex('            Some(format!('):render.rindex('        })')]
        f.write("fn block(ty:&str,key:&str,file:&str,fields:&str)->String{"+block.replace('Some(format!(', 'format!(').replace('&files[file].0','file').strip()[:-1]+"}\n")
    private+='fn render_string(input:&str)->String{'+render[render.index('            let mut s = String::from'):render.index('        Node::Option(item)')].replace('r.str()?','input')
    dev=(src/'development.rs').read_text()
    private+='fn command_result(topic:&str,tag:u32,checked:Vec<u8>)->String{'+dev[dev.index('    let bytes = variant.tag'):dev.index('    let topic = q')].replace('variant.tag','tag').replace('checked.bytes','checked')+'let topic=q(topic);'+dev[dev.index('    format!',dev.index('    let topic = q')):dev.index('#[cfg(all(test')]
    row=dev[dev.index('            let form = match'):dev.index('        }\n    }\n    format!')]
    row=row.replace('commands.push(format!','return format!').replace('));',');').replace('tool.path','tool').replace('variant.name','name').replace('command_fields(desc, variant.node)','fields')
    private+='fn panel_row(tool:&str,name:&str,f:u32,fields:&str)->String{ use exact_game_core::authoring::Form; let form=[Form::Named,Form::Positional,Form::Unit][f as usize];'+row+'}\n'
    inspect=(src/'inspect.rs').read_text()
    private+=resident[resident.index('pub(crate) fn opt'):resident.index('/// An answer that refuses')]
    private+='fn project_row(path:&str,identity:&str,file:&str,text:Option<&str>,canonical:&str)->String{let mut out=Vec::new();'+inspect[inspect.index('    let (p, f, text)'):inspect.index('    crate::describe::members')].replace('&file.0','file')+'out.pop().unwrap()}\n'
    fmt=render[render.index('        out.push(format!'):render.index('    });\n    out.join')]
    fmt=fmt.replace('q(&m.name)','q(name)').replace('q(desc.type_name(m.node))','q(ty)').replace('q(&m.unit)','q(unit)').replace('shape(desc, m.node)','shape').replace('hints(desc, m.node)','hints')
    private+='fn control(name:&str,ty:&str,unit:&str,variants:&str,effective:Option<&str>,raw:Option<&str>,source:bool,shape:&str,children:&str,hints:&str)->String{let mut out=vec![];'+fmt+'out.pop().unwrap()}\n'
    tick=value[value.index("        let (whole, frac) = number.split_once"):value.index("        let signed = neg &&")]
    tick=tick[:tick.index("            let message")]+"            return (3,0);\n"+tick[tick.index("        }\n        let frac"):]
    tick=tick[:tick.index("        let past =")]+"        let past = || (2,0);\n"+tick[tick.index("        if self.near.has"):]
    tick=tick.replace("self.desc.hz()","hz").replace("self.near.has(Seed::DurationProduct)","early").replace("return Ok(ticks);","return (0,ticks);")
    private+='fn ticks(number:&str,unit:&str,hz:u32,early:bool)->(u32,u128){'+tick+'(1,ticks)}\n'
    env['ST_VALUES']=str(src.parent/'tests/values.rs')
    (out/'private.rs').write_text('use std::fmt;\n'+private)
    env['ST_PRIVATE']=str(out/'private.rs')
    def library(name):
        files={f for line in build.splitlines() if line.startswith('{')
               for f in json.loads(line).get('filenames',[])
               if re.fullmatch('lib'+name+r'(?:-[a-f0-9]+)?\.rlib',Path(f).name)}
        assert len(files)==1,(name,files)
        return files.pop()
    core=library('exact_game_core')
    run('rustc','--extern','exact_game_core='+core,'-Cdebug-assertions=yes','--edition=2021','-O','-Coverflow-checks=yes',here/'oracle/probe.rs','--extern',
        'exact_game_scene_text='+library('exact_game_scene_text'),
        *['-Ldependency='+str(d) for d in sorted(dirs)],'-Lnative=.','-lstatic=st','-o','probe')
    if mode=='bench':
        rows=['pair,engine,ns,checksum,peak_rss_bytes']
        mac=platform.system()=='Darwin'
        for i in range(7):
            check=set()
            for engine in (['K','Rust'] if i%2 else ['Rust','K']):
                raw=run('time',*(['-l'] if mac else ['-f','%M maximum resident set size']),'./probe',engine)
                ns,checksum=raw.splitlines()[0].split()
                rss=int(re.search(r'(\d+)\s+maximum resident set size',raw)[1])
                rows.append(f'{i},{engine},{ns},{checksum},{rss if mac else rss*1024}')
                check.add(checksum)
            assert len(check)==1
        print('\n'.join(rows))
        sys.exit(0)
    edit_counts=dict(zip(('written','path','value','missing','left_out','grows','variant','step','insertions','replacements','second_file'),
        map(int,run('./probe','genedits').split())))
    assert len(edit_counts)==11 and min(edit_counts.values())>0
    edit_total=sum(list(edit_counts.values())[:8])
    assert edit_total>=1000000 and edit_counts['written']==edit_counts['insertions']+edit_counts['replacements']
    limits=run('./probe','lex-limits','rust')
    assert limits==run('./probe','lex-limits','single')
    assert limits==run('./probe','lex-limits','adapter')
    large_lex=limits.splitlines()
    assert large_lex==Path('oracle/lex_limits.tsv').read_text().splitlines()[1:] and large_lex
    lex=run('./probe','lex')
    if mode=='record': (vectors_dir/'lex.hex').write_text(lex)
    assert lex==(vectors_dir/'lex.hex').read_text()
    keyed=int(run("./probe","genkeyed"))
    assert keyed>=1000000
    colors=int(run("./probe","gencolors"))
    assert colors>=1000000
    expansions=int(run("./probe","genbounds"))
    assert expansions>=1000000
    controls=int(run("./probe","gencontrols"))
    assert controls>=1000000
    metadata=int(run('./probe','genmeta'))
    assert metadata>=1000000
    projections=int(run("./probe","genprojection"))
    assert projections>=1000000
    panels=int(run("./probe","genpanel"))
    assert panels>=1000000
    near_queries=int(run("./probe","gennear"))
    assert near_queries>=1000000
    durations=int(run("./probe","genexact"))
    assert durations>=1000000
    structures=int(run("./probe","genstructure"))
    assert structures>=1000000
    grammar=int(run('./probe','gengrammar'))
    assert grammar>=1000000
    genlex=int(run('./probe','genlex'))
    assert genlex>=1000000
    for name in ['meta','keyed','colors','bounds','reports','controls','types','projection','panel','reasons','exact','cycles','shapes','edits','grammar','transport','near','numbers']:
        data=run('./probe',name)
        file=(vectors_dir/(name+'.hex'))
        if mode=='record': file.write_text(data)
        assert file.read_text()==data
    generated_transport=int(run('./probe','gentransport'))
    assert generated_transport>=1000000
    gennumbers=int(run('./probe','gennumbers'))
    assert gennumbers>=1000000
    data=run('./probe','record')
    if mode=='record': (vectors_dir/'paths.hex').write_text(data)
    assert data==(vectors_dir/'paths.hex').read_text()
    generated=int(run('./probe','random'))
    assert generated>=1000000

vectors=(vectors_dir/'paths.hex').read_text().splitlines()
tests='\n'+Path('oracle/replay.lsrk').read_text()+'\n'+Path('oracle/transport.lsrk').read_text()+'\n'+Path('oracle/keychecks.lsrk').read_text()
tests+='\npub fn test_paths() -> u32:\n\tfacets no_gc, fuel\n\treturn st_paths('+literal(bytes.fromhex(''.join(vectors)))+')\n'
lexical=(vectors_dir/'lex.hex').read_text().splitlines()
tests+='\npub fn test_lex() -> u32:\n\tfacets no_gc, fuel\n\treturn st_lex_vectors('+literal(bytes.fromhex(''.join(lexical)))+')\n'
counts={}
for name,fn in [('meta','st_meta'),('keyed','st_keyed'),('colors','st_colors'),('bounds','st_bounds'),('reports','st_reports'),('controls','st_controls'),('types','st_types'),('projection','st_projection_vectors'),('panel','st_panel_vectors'),('reasons','st_reasons'),('exact','st_exact'),('cycles','st_graphs'),('shapes','st_shapes'),('edits','st_edits'),('grammar','st_grammar_vectors'),('transport','st_transport'),('near','st_near_vectors'),('numbers','st_numbers')]:
    answers=(vectors_dir/(name+'.hex')).read_text()
    counts[name]=len(answers.splitlines())
    tests+=f'\npub fn test_{name}() -> u32:\n\tfacets no_gc, fuel\n\treturn {fn}('+literal(bytes.fromhex(answers))+')\n'
passed=test(source)
if mode in ('record','replay'): sys.exit(0)
mutants=[
    ('keyed','if slots[j]<w:', 'if slots[j]>w:'),
    ('keyed','order[source]=i','order[source]=source'),
    ('transport', 'if name.len>6 and name.eq_at', 'if name.len>=6 and name.eq_at'),
    ('transport', 'if count==offsets.len: return -2', 'if count!=offsets.len: return -2'),
    ('transport', 'work.near=extra', 'work.near=count'),
    ('transport', 'if last==1 and same: return 4', 'if last==1 and not same: return 4'),
    ('transport', 'if kind>3 or (calls.len', 'if kind>=3 or (calls.len'),
    ('shapes', 'if tag==6: return st_emit(edit dst:, edit n:, s: b",', 'if tag==5: return st_emit(edit dst:, edit n:, s: b",'),
    ('projection', 'if compare and not ok: return 7', 'if compare and ok: return 7'),
    ('shapes', 'if row.child>=f.node: return -2\n\t\t\tframes[top]', 'if false: return -2\n\t\t\tframes[top]'),
    ('lex', '\t\t\tif not st_emit(edit dst:, edit n:, s: b"`"): return false\n\t\t\tlet j=base_encode_scalar(x: f.x, at: n, edit dst:)', '\t\t\tif not st_emit(edit dst:, edit n:, s: b"`"): return true\n\t\t\tlet j=base_encode_scalar(x: f.x, at: n, edit dst:)'),
    ('grammar', '\tif tags[p.i]==ST_END: return true', '\tif tags[p.i]==ST_END: return false'),
    ('grammar', '\tif tags[h]==ST_WORD_TAG:', '\tif true:'),
    ('grammar', '\t\t\t\tif close==ST_NONE: return 2\n\t\t\tif tok!=ST_END: p.i+=1', '\t\t\t\tif false: return 2\n\t\t\tif tok!=ST_END: p.i+=1'),
    ('edits', '\t\tif start>end or end>past or past>text.len: return -2', '\t\tif start>=end or end>past or past>text.len: return -2'),
    ('meta', 'frame.source!=0 and raw', 'frame.source!=0 or raw'),
    ('meta', 'else if walk.step==3:', 'else if true:'),
    ('meta', 'if end<start or end>pool.len: return -2\n\t\tif i!=0 and not st_emit', 'if end<=start or end>pool.len: return -2\n\t\tif i!=0 and not st_emit'),
    ('keyed','return a<b\n\nfn st_sift','return a>b\n\nfn st_sift'),
    ('keyed','cmp==0 and upper','cmp==0 and not upper'),
    ('keyed','if duplicate and mode!=2:', 'if duplicate and mode==2:'),
    ('transport','if rows.len%7!=0: return -2','if rows.len%7==0: return -2'),
    ('transport','let past=base_padded(x: description, hex: true','let past=base_padded(x: digest, hex: true'),
    ('lex','if x<=0x10ffff: x=x*16+d','if x<0x10ffff: x=x*16+d'),
    ('edits','start>end or end>past or past>text.len','start>end or past>text.len'),
    ('transport','if total<=67108864: frame[n]', 'if total<67108864: frame[n]'),
    ('types','nodes[j+1]>0xffffffff or nodes[j+2]>0xffffffff', 'nodes[j+1]>0xffffffff and nodes[j+2]>0xffffffff'),
    ('bounds','if ah!=0 and bh!=0:', 'if ah!=0 or bh!=0:'),
    ('shapes','if child_size>0xffffffffffffffff-f.size:', 'if child_size>=0xffffffffffffffff-f.size:'),
    ('panel','s: b"exact.dev/"','s: b"exact.dec/"'),
    ('transport','op.len==5 and op.eq_at','op.len>=5 and op.eq_at'),
    ('colors','dst[3]=255','dst[3]=254'),
    ('transport','proposed>ceiling and not unchecked','proposed>=ceiling and not unchecked'),
    ('grammar','not faults and start==0','faults and start==0'),
    ('exact','if unit==2: skip=3','if unit==2: skip=2'),
    ('exact','single: single and not through','single: false'),
    ('cycles', 'if total>=8: shown=6', 'if total>8: shown=6'),
    ('shapes', 'if tag==3: size=5', 'if tag==3: size=4'),
    ('shapes', 'if base_control(x):', 'if x==0:'),
    ('shapes', 'if ok: return base_hex', 'if not ok: return base_hex'),
    ('shapes', 'if key==path.len: return key', 'if key==path.len: return 0'),
    ('shapes', 'if paths[i]>ST_TYPE_PATH', 'if paths[i]>=ST_TYPE_PATH'),
    ('shapes', 'if tag==5: d+=1', 'if tag==6: d+=1'),
    ('shapes', 'v: tag)\n\tif base_hex', 'v: 0)\n\tif base_hex'),
    ('bounds','size>=max_made','size>max_made'),
    ('bounds','proposed>ST_PATHS_HELD','proposed>=ST_PATHS_HELD'),
    ('reports','if i>0 and not st_emit(edit dst:, edit n:, s: b"\\x0a")','if i>1 and not st_emit(edit dst:, edit n:, s: b"\\x0a")'),
    ('controls','shape==16 and index<count','shape==16 and index<=count'),
    ('controls','not source or not written','not source and not written'),
    ('types','a==0 or a>b','a==0 or a>=b'),
    ('types','if k==1: return st_emit','if k==9: return st_emit'),
    ('projection','if role==3:', 'if role==4:'),
    ('projection','a.len==b.len and a.eq_at(0,b)','a.len==b.len'),
    ('panel','tool and tags[i]!=6','tool and tags[i]==6'),
    ('panel','if success: return -1-as_i64(stage)','if success: return -1'),
    ('reasons','if why==5: return st_emit(edit dst:, edit n:, s: b"variant")','if why==9: return st_emit(edit dst:, edit n:, s: b"variant")'),
    ('edits', 'next==3 and job[1]>=files','next==3 and job[1]>files'),
    ('edits', 'if not bare: sep=2', 'if bare: sep=2'),
    ('edits', 'if tag==17: return 4', 'if tag==17: return 6'),
    ('grammar', 'depth>ST_ENTITY_NESTING', 'depth>=ST_ENTITY_NESTING'),
    ('grammar', 'if code==17:', 'if code==70:'),
    ('transport', 'if whole>8 and i==4', 'if whole>9 and i==4'),
    ('transport', 'count==ST_TYPE_SEGMENTS', 'count>ST_TYPE_SEGMENTS'),
    ('transport', 'digest(data.take(split))!=', 'digest(data.take(split))=='),
    ('transport', 'if memo[child]==2', 'if memo[child]==1'),
    ('transport', 'word: description, rounds: 1', 'word: description, rounds: 2'),
    ('transport', 'if suggested:', 'if not suggested:'),
    ('transport', 'total>67108864', 'total>=67108864'),
    ('transport', 'if c<32:', 'if c<=32:'),
    ('transport', 'if not held: return true', 'if held: return true'),
    ('transport', 'flag==0 or flag==7', 'flag==0 and flag==7'),
    ('transport','job[2]<1023','job[2]<1022'),
    ('transport','last==2 and status==2','last==2 and status==1'),
    ('transport', 'if job[1]==3', 'if job[1]==0'),
    ('transport', 'if s.len/2>dst.len: return -3', 'if s.len/2>=dst.len: return -3'),
    ('transport', 'if failed or last>6', 'if failed and last>6'),
    ('near', 'winner[i]=candidate[i]', 'winner[i]=0'),
    ('near', 'state[2]<cost', 'state[2]>cost'),
    ('near', 'next>ST_ROWS_HELD', 'next>=ST_ROWS_HELD'),
    ('numbers', 'carry!=0', 'carry==0'),
    ('numbers', 'not point and not exp', 'not point or not exp'),
    ('lex', 'width%2!=0', 'width%2==0'),
    ('paths', 'segments==ST_KEY_SEGMENTS', 'segments>ST_KEY_SEGMENTS'),
    ('paths', 'and digit>5', 'and digit>=5'),
    ('paths', 'return as_i64(written)\n\t\tdst', 'return -1\n\t\tdst'),
]
from seeded import directed
mutations,mutation_status=directed(source,mutants,out,run,laser,env['K_PIN'])
(out/'differential.json').write_text(json.dumps(dict(commands=commands,mutations=mutations,
    passed=passed,source_sha256=sha(source.encode())),indent=2))
if mode in ("record","diff"): sys.exit(0)
from adapter.overlay import integrate
integrated=integrate(here,out,root,run,env)
from audit import inventory
integrated['inventory']=inventory(root,out/'tree',integrated)
evidence=dict(compiler_pin=env['K_PIN'],exact3_pin=env['EXACT3_PIN'],rustc=run('rustc','--version',cwd=game).strip(),
    host=platform.platform(),source_sha256=sha(source.encode()),vendors=vendors,commands=commands,
    rungs={3:integrated,1:dict(wasm_paths=wasm_paths,wasm_artifact=wasm_artifact,approved=native['lean_approved'],residual=native['lean_total']-native['lean_approved'],wasm_bytes=(out/'st.wasm').stat().st_size),
           2:dict(generated_edits=edit_total,edit_outcomes=edit_counts,lexer_limits=dict(count=len(large_lex),runs=large_lex),generated_keys=keyed,colors=colors,expansions=expansions,controls=controls,metadata=metadata,projections=projections,panels=panels,near_queries=near_queries,durations_and_floats=durations,generated_structures=structures,generated_grammar=grammar,header_and_args=generated_transport,generated_numbers=gennumbers,additional=counts,lex_vectors=len(lexical),generated_lex=genlex,path_vectors=len(vectors),random_paths=generated,three_arm_tests=passed,mutation_status=mutation_status,rejected=mutations)})
(out/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
print(evidence['rungs'])
