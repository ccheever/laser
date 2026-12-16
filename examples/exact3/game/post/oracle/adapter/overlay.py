"""Stage a disposable workspace. Patch production bodies only."""
import os, json, shutil
from pathlib import Path
rust=Path(os.environ['RUST_TREE'])
work=Path(os.environ['W'])
game=work/'tree/game'
post=game/'post'
game.mkdir(parents=True,exist_ok=True)
for base,dest,omit in [(rust,game.parent,'game'),(rust/'game',game,'post')]:
    for path in base.iterdir():
        if path.name not in (omit,'target','.git') and not (dest/path.name).exists():
            (dest/path.name).symlink_to(path)
shutil.copytree(rust/'game/post',post,dirs_exist_ok=True)
src=post/'src'
(post/'build.rs').write_text('fn main(){ println!("cargo:rustc-link-search=native='+str(work)+'"); println!("cargo:rustc-link-lib=static=gp"); }')
shutil.copy(work/'abi/post.rs',src/'bindings.rs')
def replace(path,start,end,body):
    p=src/(path+'.rs')
    s=p.read_text()
    i=s.index(start)
    j=s.index(end,i+len(start)) if end else i+len(start)
    p.write_text(s[:i]+body+s[j:])
def patch(file,old,new):
    replace(file,old,None,new)
def body(path,marker,code,after=''):
    p=src/(path+'.rs')
    s=p.read_text()
    start=s.index('{',s.index(marker,s.index(after)))
    end=s.index('\n    }',start)
    p.write_text(s[:start+1]+'\n        '+code+s[end:])
patch('lib','#![forbid(unsafe_code)]','#![deny(unsafe_code)]\n#[allow(unsafe_code)] mod bindings;')
body('builtins','pub fn map(', 'crate::bindings::gp_tone(self as u32,x).unwrap()')
body('agx','pub fn map_rgb(','''let mut dst=[0.;3];
        assert!(crate::bindings::gp_agx(self.exposure,self.contrast,self.saturation,rgb[0],rgb[1],rgb[2],&mut dst).unwrap());
        dst''')
schema=json.loads(Path(__file__).with_name('schema.json').read_text())
decode=[]
encode=[]
for i,(name,file,methods,fields) in enumerate(schema):
    n=0
    parts=[]
    expressions=[]
    for f,t in fields:
        key='v.'+f
        if t=='ToneCurve':
            expr='match w[0]{0=>ToneCurve::None,1=>ToneCurve::Reinhard,2=>ToneCurve::Filmic,_=>unreachable!()}'
            expressions.append(key+' as u32')
        elif t=='u32':
            expr=f'w[{n}]'
            expressions.append(key)
        elif t=='[u8; 4]':
            expr=f'w[{n}].to_le_bytes()'
            expressions.append('u32::from_le_bytes('+key+')')
        elif t=='f32':
            expr=f'f32::from_bits(w[{n}])'
            expressions.append(key+'.to_bits()')
        else:
            expr=f'std::array::from_fn(|i|f32::from_bits(w[{n}+i]))'
            expressions.extend(key+f'[{j}].to_bits()' for j in range(int(t[-2])))
        parts.append(f+':'+expr)
        n=len(expressions)
    decode.append(f'fn unpack{i}(w:&[u32])->{name}{{{name}{{'+','.join(parts)+'}}')
    encode.append(f'fn words{i}(v:{name})->[u32;{n}]{{['+','.join(expressions)+']}')
    for j,method in enumerate(methods):
        if not j and i==2:continue
        path='presets' if j and i in (0,1,2,7) else file
        after=('impl Default for ' if j==0 else 'impl ')+name+' {'
        exposure='exposure.to_bits()' if j and i==1 else '0'
        body(path,'fn '+method+'(',f'crate::unpack{i}(&crate::values({i},{j},{exposure}))',after)
with (src/'lib.rs').open('a') as out:
    print(*decode,*encode,sep='\n',file=out)
    print("""fn values(i:u32,j:u32,e:u32)->[u32;25]{
        let mut w=[0;25];
        assert!(bindings::gp_values(i,j,e,&mut w).unwrap()>0);
        w
    }""",file=out)
for method,at,expr in [('sun',0,'sun_direction.map(f32::to_bits)'),('max_distance',3,'[metres.to_bits()]'),('thickness',4,'[metres.to_bits()]'),('strength',5,'[strength.to_bits()]'),('fade',6,'[start.to_bits(),end.to_bits()]'),('steps',8,'[steps]')]:
    base='crate::values(8,0,0)' if method=='sun' else 'crate::words8(self)'
    body('contact_shadows','fn '+method+'(',f'let mut w={base}; assert!(crate::bindings::gp_contact({at},&{expr},&mut w).unwrap()); crate::unpack8(&w)')
for mode,method in enumerate(('daylight','golden_hour','twilight','night')):
    body('presets','fn '+method+'(',f'let mut w=[0;27]; assert!(crate::bindings::gp_preset({mode},exposure.to_bits(),&mut w).unwrap()); Self::decode(&w)','impl LookPreset {')
with (src/'presets.rs').open('a') as out:
    print("""impl LookPreset {
    fn decode(w:&[u32])->Self{
        Self{ao:(w[26]&1!=0).then(||crate::unpack6(w)),
             contact_shadows:(w[26]&2!=0).then(||crate::unpack8(&w[4..])),
             grade:crate::unpack1(&w[13..]),
             bloom:(w[26]&4!=0).then(||crate::unpack7(&w[18..])),
             tone_map:crate::unpack2(&w[21..]),
             vignette:crate::unpack0(&w[22..])}
    }
    fn words(&self)->[u32;27]{
        let mut w=[0;27];
        if let Some(v)=self.ao {w[..4].copy_from_slice(&crate::words6(v)); w[26]|=1;}
        if let Some(v)=self.contact_shadows {w[4..13].copy_from_slice(&crate::words8(v)); w[26]|=2;}
        if let Some(v)=self.bloom {w[18..21].copy_from_slice(&crate::words7(v)); w[26]|=4;}
        w[13..18].copy_from_slice(&crate::words1(self.grade));
        w[21]=self.tone_map.curve as u32;
        w[22..26].copy_from_slice(&crate::words0(self.vignette));
        w
    }
}""",file=out)
for method,tag,arg in [('ao',6,'ao'),('contact_shadows',8,'shadows'),('bloom',7,'bloom'),('vignette',0,'')]:
    for op,vals in [('without_'+method,'[]')]+([(method,f'crate::words{tag}({arg})')] if arg else []):
        body('presets','fn '+op+'(',f'let mut w=self.words(); assert!(crate::bindings::gp_edit({tag},&{vals},&mut w).unwrap()); Self::decode(&w)')
for op,builtins in [('apply','false'),('apply_builtins','true')]:
    body('presets','fn '+op+'(','''let mut ids=[0;6];
        let n=crate::bindings::gp_apply(self.words()[26],self.vignette.strength,'''+builtins+''',&mut ids).unwrap();
        for &id in &ids[..n as usize]{match id {
          0=>view.post(self.vignette),1=>view.post(self.grade),2=>view.post(self.tone_map),
          6=>view.post(self.ao.unwrap()),7=>view.post(self.bloom.unwrap()),8=>view.post(self.contact_shadows.unwrap()),_=>unreachable!()
        }}''')
replace('scale','    assert!(', '\n}', '''    match crate::bindings::gp_scale(percent.into()).unwrap() {
        0=>(),1=>view.instance("exact.scene_scale").look(SceneScale(percent)),
        _=>panic!("scene scale must be 1 to 100 percent"),
    };'''.replace('1=>view.instance("exact.scene_scale").look(SceneScale(percent)),','1=>{view.instance("exact.scene_scale").look(SceneScale(percent));},'))
replace('scale','        let size = self','        let next =','''        let mut scaled=[0;2];
        let percent=self.scales.get(view.0).copied().unwrap_or_default();
        let size=crate::bindings::gp_scaled(pixels[0],pixels[1],percent.into(),skipped,&mut scaled).unwrap().then_some(scaled);
''')
replace('steps','    let mut any_depth_read','\n}', '''    let mut seen=false;
    for step in declaration.steps {
        for reads in step.reads {
            let n=reads.iter().filter(|&&s|s=="post.depth").count();
            seen|=n!=0;
            let fix=match crate::bindings::gp_validate(reads.len() as u32,n as u32,E::DEPTH,step.filtered).unwrap(){
                0=>continue,
                1=>format!("reads {} textures; an effect step reads at most 4 textures",reads.len()),
                2=>"reads `post.depth` more than once".to_owned(),
                3=>"reads `post.depth` without setting `DEPTH = true`".to_owned(),
                _=>"sets `filtered: true` while reading `post.depth`; use `filtered: false` and `textureLoad`".to_owned()
            };
            panic!("effect `{}` step `{}` {}",E::NAME,step.fragment,fix)
        }
    }
    if crate::bindings::gp_finish(E::DEPTH,seen,0).unwrap()!=0{
        panic!("effect `{}` declares `DEPTH = true` with steps, so at least one step must read `post.depth`",E::NAME);
    }''')
patch('steps','const fn minimum_output_level','fn minimum_output_level')
body('steps','fn minimum_output_level','''let mut n=256;
        for step in self.steps {
            n=crate::bindings::gp_minimum(n,step.level.into(),step.target.is_some()).unwrap();
        }
        u8::try_from(n).ok()''')
patch('lib','let minimum = const {','let minimum = {')
replace('steps','    size[0]\n','\n}', '    crate::bindings::gp_fits(size[0],size[1],level.into()).unwrap()')
replace('steps','        let prior = (0..n)', '            variants[n] = variants[k];','''        let equal=step.reads.iter().enumerate().fold(0,|bits,(i,&r)|bits | (u32::from(r==reads)<<i));
        let k=crate::bindings::gp_variant(n as u32,equal,scratch).unwrap() as usize;
        if k!=n {
''')
replace('schedule','    const READS:', '\n}', '''    const READS: [&[&str]; 3] = [
        &["post.scene","post.depth"],&["post.a","post.depth"],&["post.b","post.depth"]];
    let mut passes=Vec::new();
    let mut row=[0;6];
    let mut i=0;
    while crate::bindings::gp_schedule(count,i,LIT,linear,depth,coverage,reversed,skipped,narrow,has_hud,&mut row).unwrap()!=0 {
        let into=SOURCES[1+i.wrapping_sub(1+u32::from(!LIT||depth)) as usize%2];
        let scene=PassTarget::Linear("post.scene",pixels);
        let target=|name| match row[1] {
            1=>PassTarget::Color(name,pixels),2=>PassTarget::Linear(name,pixels),_=>PassTarget::View};
        let p=match row[0] {
            0=>ScheduledPass::color(),
            1=>ScheduledPass::depth_only().named("post.depth").target(PassTarget::Depth("post.depth",pixels)),
            2=>{
                let mut p=ScheduledPass::color().named("post.scene").target(target("post.scene"));
                if row[5]!=0 {p.clear_color=Some([0.;4]);}
                p
            },
            3=>ScheduledPass::color().named("post").target(target(into)).clear(None,true)
                .reads(&READS[row[2] as usize][..1+row[3] as usize]).effect(row[4]),
            4=>ScheduledPass::color().named("post.encoded").encoded_only().clear(None,false).depth_from(scene),
            5=>hud_pass(),
            _=>unreachable!(),
        };
        passes.push(p);
        i+=1;
    }
    passes''')
patch('schedule','!(state.linear || producer_depth)\n                || state.active.iter().any(|a| entries[a.entry].depth)','crate::bindings::gp_depth(state.linear,producer_depth,state.active.iter().any(|a|entries[a.entry].depth)).unwrap()')
patch('schedule','if let Some(at) = automatic.filter(|_| !state.linear || state.active.len() > 1) {','let op=crate::bindings::gp_automatic(state.linear,automatic.is_some(),state.active.len() as u32).unwrap(); if op==2 { let at=automatic.unwrap();')
patch('schedule','if state.linear && state.active.is_empty() {','if op==1 {')
replace('schedule','        if post.seeded_with(PostSeed::TimeDeadlineDropped)', '            .then_some(Tick(u64::MAX))','''        let state=post.views.get(view.0)?;
        crate::bindings::gp_until(state.active.iter().any(|a|post.entries[a.entry].time),post.seeded_with(PostSeed::TimeDeadlineDropped)).unwrap()
''')
body('lib','fn selection_kind(', 'bindings::gp_selection(multi,lit,self.steps.is_some(),self.depth).unwrap()')
for i,(name,args) in enumerate([('f32','value.to_bits(),0,0,0'),('vec3','value[0].to_bits(),value[1].to_bits(),value[2].to_bits(),0'),('colour','u32::from_le_bytes(value),0,0,0'),('step','value,0,0,0'),('vec4','value[0].to_bits(),value[1].to_bits(),value[2].to_bits(),value[3].to_bits()')]):
    body('lib','pub fn '+name+'(',f'let mut w=[0;4]; assert!(bindings::gp_parameter({i},{args},&mut w).unwrap()); self.push(w.map(f32::from_bits));')
replace('lib','    let mut bytes = snippet.pack','\n}', '''    let words=|p:&Parameters|p.values.iter().flatten().map(|x|x.to_bits()).collect::<Vec<_>>();
    let fields=snippet.fields().iter().map(|f|u32::from(f.blend==ParameterKind::Step)).collect::<Vec<_>>();
    let mut bytes=vec![0;PAYLOAD_BYTES];
    assert_eq!(bindings::gp_pack(&words(&a),&words(&b),&fields,&mut bytes).unwrap(),0);
    bytes''')
patch('lib','active.bytes.copy_within(SLOTS * 16..SLOTS * 32, 0);','bindings::gp_settle(&mut active.bytes).unwrap();')
replace('lib','                        let transitioning = bytes','                        state.active[at].bytes = bytes;', '''                        let mut bytes=bytes;
                        let transitioning=bindings::gp_change(transfers_kept,&state.active[at].bytes,&mut bytes).unwrap();
''')
replace('lib','                let flags = [','                out.update_payload(active.payload', '''                bindings::gp_transfers(order as u32,active_len as u32,state.linear,&mut active.bytes).unwrap();
''')

# Owner storage lives in the generated session. The producer keeps renderer
# objects, which cannot be reconstructed from their numeric handles.
shutil.copy(work/'store/store.rs',src/'store.rs')
build=post/'build.rs'
build.write_text(build.read_text().replace('static=gp");','static=gp"); println!("cargo:rustc-link-lib=static=store");'))
patch('lib','mod bindings;', '''mod bindings;
#[allow(unsafe_code)] mod store;
struct Native(store::host::Session);
impl Default for Native {
    fn default()->Self {
        let mut session=store::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        Self(session)
    }
}''')
replace('scale','    scales: KeyMap','\n}', '    native: Native,')
patch('scale','self.scales.set(view.0, percent);','assert!(self.native.0.set_scale(0,view.0,percent.into()).unwrap());')
patch('scale','self.scales.remove(view.0);\n        self.scheduled.remove(view.0);','self.native.0.forget_scale(0,view.0).unwrap();')
patch('scale','self.scales.remove(view.0);','assert!(self.native.0.set_scale(0,view.0,0).unwrap());')
replace('scale','        let percent=self.scales','        let mut passes', '''        let size=match self.native.0.scale_pass(0,view.0,pixels[0],pixels[1],skipped,has_hud,&mut scaled).unwrap(){
            0=>return None,1=>None,2=>Some(scaled),_=>panic!("scale storage"),
        };
''')
patch('lib','pub struct Post {','pub struct Post {\n    native: Native,')
patch('lib','            box_steps: None,','            native: Native::default(),\n            box_steps: None,')
patch('lib','if !self.entries.iter().any(|entry| entry.id == ToneMap::ID) {','if self.native.0.declare(0,ToneMap::ID).unwrap()==0 {')
patch('lib','!self.entries.iter().any(|entry| entry.id == E::ID),','self.native.0.declare(0,E::ID).unwrap()==0,')
patch('lib','if self.views.get(view.0).is_some_and(|state| state.retiring) {','let event=self.native.0.begin(0,view.0,changes.tick().0).unwrap(); assert_ne!(event,3); if event==2 {')
patch('lib','for active in state.active {','''for active in state.active {
                self.release(view.0,&active);''')
patch('lib','            return;\n        }\n        let invalidate', '            assert!(self.native.0.finish(0,view.0).unwrap());\n            return;\n        }\n        let invalidate')
patch('lib','if state.tick != changes.tick() {','if event==1 {')
patch('lib','let active = state.active.remove(at);','''let active = state.active.remove(at);
                let ordinal=active.owner.ordered_ordinal("exact.post").expect("ordered post");
                self.native.0.erase(0,view.0,ordinal,active.entry as u32,invalidate).unwrap();''')
patch('lib','                state.scheduled = None;', '                self.native.0.invalidate(0,view.0).unwrap();\n                state.scheduled = None;')
patch('lib','(hooks.sync)(state, &self.entries, out);','''let previous=state.active.iter().find(|a|a.owner.ordered_ordinal("exact.post")==Some(u32::MAX)).map(|a|a.entry);
                (hooks.sync)(state, &self.entries, out);
                if let Some(entry)=previous {
                    self.native.0.erase(0,view.0,u32::MAX,entry as u32,invalidate).unwrap();
                }''')
replace('lib','            exact_game_core::data::shared_sort_by_key','            let active_len', '''            for a in &state.active {
                let ord=a.owner.ordered_ordinal("exact.post").expect("post declarations use the ordered channel");
                assert!(self.native.0.put(0,view.0,ord,a.entry as u32,a.payload.index(),a.transitioning,invalidate).unwrap());
            }
            for i in 0..state.active.len() {
                let id=self.native.0.ordered(0,view.0,i as u32).unwrap();
                let slot=state.active.iter().position(|a|u64::from(a.payload.index())+1==id).unwrap();
                state.active.swap(i,slot);
            }
''')
patch('lib','if state.scheduled == Some(next) {','if !self.native.0.schedule(0,view.0,next.0 as u32,pixels[0],pixels[1],reversed,skipped,has_hud).unwrap() {')
patch('schedule','let state = post.state(view);','assert!(post.native.0.scene(0,view.0,linear).unwrap()); let state = post.state(view);')
patch('schedule','state.retiring = true;','assert!(self.native.0.forget(0,view.0).unwrap()); state.retiring = true;')
with (src/'lib.rs').open('a') as out:
    print('''impl Post {
        fn release(&mut self,view:u32,a:&Active) {
            self.native.0.erase(0,view,a.owner.ordered_ordinal("exact.post").unwrap(),a.entry as u32,true).unwrap();
        }
    }''',file=out)

# Build-time projection is confined to the Rust associated constants.
import collections
decl={}
rows=collections.defaultdict(lambda:collections.defaultdict(list))
for line in (work/'constants.txt').read_text().splitlines():
    op, *args=line.split()
    i,*v=map(int,args)
    if op=='effect':
        decl[i]=v
    else:
        rows[i][v[0]].append(v[2:])
literals={}
for line in (Path('shaders.lsrk').read_text()+Path('catalog.lsrk').read_text()).splitlines():
    if line.startswith('const '):
        literals[line.split(':')[0].split()[1]]=line.split('=b',1)[1]
textures=json.loads(literals['GP_TEXTURES']).split()
fragments=json.loads(literals['GP_FRAGMENTS']).split()
for file,marker in [('bloom','const CHAIN:'),('ao','const AO_STEPS:'),('contact_shadows','const CS_STEPS:'),('agx','const AGX_WGSL:')]:
    replace(file,marker,'impl Effect for ','')
for i,(name,file,_,fields) in enumerate(schema):
    code,*kinds=decl[i]
    assert len(kinds)==len(fields)
    head=f'impl Effect for {name} {{'
    parts=[head,"const NAME: &'static str="+literals[f'GP_{i}_NAME']+';',
           "const WGSL: &'static str="+literals[f'GP_{i}_SOURCE']+';',
           f'const DEPTH: bool={str(bool(code&16)).lower()};',
           f'const GLOBALS: bool={str(bool(code&32)).lower()};',
           "const FIELDS: &'static [SnippetField]=&["]
    for j,k in enumerate(kinds):
        blend='Step' if k==3 else 'Blend'
        parts.append('SnippetField{name:'+literals[f'GP_{i}_F{j}']+',blend:ParameterKind::'+blend+'},')
    parts.append('];')
    if code&64:
        prefix=json.loads(literals['GP_STEP_NAMES']).split()[i-6]
        parts.append("const STEPS: Option<&'static EffectSteps>=Some(&EffectSteps{"+f'vertex:"{prefix}_vertex",single:"{prefix}_single",steps:&[')
        for variants in rows[i].values():
            level,target,shift,filt,blend,*_=variants[0]
            reads=','.join('&'+json.dumps([textures[k] for k in row[6:6+row[5]]]) for row in variants)
            dest=f'Some(("{textures[target]}",{shift}))' if target else 'None'
            parts.append('EffectStep{fragment:"'+fragments[variants[0][9]]+'",reads:['+reads+'],target:'+dest+
                         ',level:'+str(level)+',filtered:'+str(bool(filt)).lower()+',blend:Blend::'+('Alpha' if blend else 'Opaque')+'},')
        parts.append(']});')
    parts.append('''fn parameters(&self,out:&mut Parameters) {
        let mut data=[0;32];
        let n=crate::bindings::gp_encode(ID,&crate::wordsID(*self),&mut data).unwrap() as usize;
        for slot in data[..n*4].chunks_exact(4) {
            out.push(std::array::from_fn(|i|f32::from_bits(slot[i])));
        }
    }'''.replace('ID',str(i)))
    p=src/(file+'.rs')
    text=p.read_text()
    start=text.index(head)
    end=text.index('\n}',text.index('fn parameters(',start))
    p.write_text(text[:start]+'\n'.join(parts)+text[end:])

replace('lib','        r.name("post");','        #[cfg(not(exact_baked_shaders))]\n        let mut source', '''        let mut reg=[0;5];
        bindings::gp_register(MULTI,LIT,self.time.is_some(),self.seeded_with(PostSeed::Unscoped),self.seeded_with(PostSeed::PayloadCopied),&mut reg).unwrap();
        r.name("post");
        match reg[0] {
            0=>{r.post();},
            1=>{r.passes(&["post"]);r.lit();},
            _=>{r.passes(&["post"]);r.post_steps::<LIT>();},
        }
        if reg[1]!=0 {(self.time.unwrap().register)(r);}
        r.payload(reg[2] as usize);
        self.geometry=Some(r.geometry(&[VertexFormat::Float32],vec![0;reg[3] as usize],None));
''')
patch('lib','let seeds = u32::from(seed) | u32::from(copied) << 1;', 'let seeds=reg[4];')
replace('lib','                let pipelines =\n                    if LIT', '\n            }\n        };', '''                let choice=bindings::gp_draw(source as u32,linear,LIT && state.linear,
                    self.seeded_with(PostSeed::ProducerChoosesDepth),entry.scene_pipelines.is_some()).unwrap();
                if choice>=6 {entry.scene_pipelines.unwrap()[choice as usize-6]}
                else {entry.pipelines.unwrap()[choice as usize]}''')
replace('steps','        let variant = 2 * source','            passes.push(draw);','''        for (step,ids) in steps.declaration.steps.iter().zip(&steps.pipelines) {
            let mut plan=[0;3];
            let action=crate::bindings::gp_expand(source as u32,size[0],size[1],step.level.into(),
                step.target.map_or(0,|t|t.1.into()),matches!(pass.target,PassTarget::Linear(..)),step.target.is_some(),&mut plan).unwrap();
            if action==0 {continue}
            assert!(action<=2);
            let mut draw=pass.reads(step.reads[source]).step(ids[plan[0] as usize]);
            if action==2 {draw=draw.target(PassTarget::Linear(step.target.unwrap().0,[plan[1],plan[2]])).color_only();}
''')
patch('steps','        let mut color_slots = COLOR_BINDINGS.into_iter();','        let mut colors=0;')
replace('steps','                let binding = color_slots','                p = p.samples(binding','''                let binding=crate::bindings::gp_binding(colors,false).unwrap();
                colors+=1;
''')
patch('steps','    const COLOR_BINDINGS: [u32; 4] = [0, 2, 3, 4];','')

# The stage module has its own archive so a baked renderer never needs WGSL.
shutil.copy(work/'stage/stage.rs',src/'stage.rs')
build.write_text(build.read_text().replace('static=store");','static=store"); println!("cargo:rustc-link-lib=static=stage");'))
replace('lib',"/// An entry's parameters at the frame", 'struct Active {', '''#[cfg(not(exact_baked_shaders))]
#[allow(unsafe_code)] mod stage;
#[cfg(not(exact_baked_shaders))]
fn output(write:impl Fn(&mut [u8])->Result<u32,stage::LaserError>)->String {
    let n=write(&mut []).unwrap() as usize;
    let mut dst=vec![0;n];
    assert_eq!(write(&mut dst).unwrap() as usize,n);
    String::from_utf8(dst).unwrap()
}
#[cfg(not(exact_baked_shaders))]
fn shader_stage<const DEPTH:bool>(number:usize,function:&str,copied:bool)->String{
    output(|dst|stage::gp_stage(number as u32,function.as_bytes(),copied,DEPTH,dst))
}
fn numbered(before:&str,number:usize,after:&str)->String{
    let kind=match (before,after){
        ("post_","")=>0,
        ("post_","_effect")=>1,
        ("post_fragment_","")=>2,
        _=>unreachable!(),
    };
    name_output(kind,number as u32)
}

''')
# Pipeline names are also used by the baked configuration. Its separate
# fallback still uses the renderer data helpers.
patch('lib','    name_output(kind,number as u32)','''    #[cfg(not(exact_baked_shaders))]
    { output(|dst|stage::gp_numbered(kind,number as u32,dst)) }
    #[cfg(exact_baked_shaders)]
    { let _=kind; data::text(&[before,&data::decimal(number as u64),after]) }''')
replace('lib','        let mut source = String::from(', '        let seed = self.seeded_with', '''        let mut source=output(|dst|stage::gp_prefix(MULTI,dst));
''')

# Project static channel strings and the scale include into Rust constants.
patch('lib','self.ordered_instance("exact.post")','self.ordered_instance('+literals['GP_CHANNEL']+')')
patch('scale','view.instance("exact.scene_scale")','view.instance('+literals['GP_SCALE_CHANNEL']+')')
(src/'scale.wgsl').write_text(json.loads(literals['GP_SCALE_SOURCE']))

# Renderer keys come from the same vendored implementation as the renderer.
replace('lib','            source.push_str(&match seed {','            source.push_str(&shader_stage', '''            let ns=numbered("post_",number,"");
            let text=self.snippet.source();
            let mut tokens=Vec::new();
            let mut position=0;
            loop {
                let token=bindings::rc_next_token(text.as_bytes(),position).unwrap();
                if token==0 {break}
                tokens.push(token);
                position=token as u32;
            }
            let mut flags=vec![0;tokens.len()];
            let mut scope=|dst:&mut [u8]|bindings::rc_scope(text.as_bytes(),ns.as_bytes(),&tokens,seed,&mut flags,dst).unwrap();
            let n=scope(&mut []);
            if n==u64::MAX-1 {panic!("effect `{}` has no `fn effect`",self.name)}
            if n>>63!=0 {
                let pair=tokens[n as u32 as usize];
                let name=&text[(pair>>32) as usize..pair as u32 as usize];
                panic!("E0276: effect `{}` declares `{name}` in a function, and its module declares `{name}`: rename one, since a module declaration's references are namespaced by name",self.name);
            }
            let mut result=vec![0;n as usize];
            assert_eq!(scope(&mut result),n);
            source.push_str(std::str::from_utf8(&result).unwrap());
''')
patch('lib','self.snippet.blend::<SLOTS>(bytes, phase)','''{
                let fields=self.snippet.fields();
                let steps=fields.iter().map(|f|u8::from(f.blend==ParameterKind::Step)).collect::<Vec<_>>();
                let mut values=[0;4*SLOTS];
                assert!(bindings::rc_snippet_blend(SLOTS as u32,phase.to_bits(),&steps,bytes,&mut values).unwrap());
                fields.iter().zip(values.chunks_exact(4)).map(|(f,v)|exact_game_render_core::SnippetValue{
                    name:f.name, stepped:f.blend==ParameterKind::Step,value:std::array::from_fn(|i|f32::from_bits(v[i]))
                }).collect()
            }''')
patch('lib','    values: Vec<[f32; 4]>,','    lanes: [u32;32], used: u32,')
body('lib','fn push(&mut self, value:', '''let used=bindings::gp_append(self.used,&value.map(f32::to_bits),&mut self.lanes).unwrap();
        assert_ne!(used,0,"an effect has at most eight parameter fields");
        self.used=used;''')
replace('lib','    assert_eq!(\n        a.values.len(),','    let fields=snippet.fields()', '''    assert_eq!(a.used as usize,E::FIELDS.len(),"effect `{}` must classify every parameter field",E::NAME);
    assert_eq!(a.used,b.used,"an effect's fields are fixed");
''')
patch('lib','&words(&a),&words(&b)','&a.lanes[..4*a.used as usize],&b.lanes[..4*b.used as usize]')
patch('lib','self.entries.iter().position(|entry| entry.id == look)','self.native.0.lookup(0,look).unwrap().checked_sub(1).map(|id|id as usize)')
# Commit membership after validation. A refused declaration may be retried.
patch('lib','self.native.0.declare(0,E::ID).unwrap()==0','self.native.0.lookup(0,E::ID).unwrap()==0')
patch('lib','self.entries.push(Entry::new::<E>());','''let entry=Entry::new::<E>();
        assert_eq!(self.native.0.declare(0,E::ID).unwrap(),0);
        self.entries.push(entry);''')
patch('steps','if depth && !drop_single_depth {','if crate::bindings::gp_single(depth,drop_single_depth).unwrap() {')
patch('steps','if scratch || n % 2 == 1 {','let flags=crate::bindings::gp_pipeline(n as u32,scratch,step.filtered).unwrap(); if flags&1!=0 {')
patch('steps','if step.filtered || scratch {','if flags&!1!=0 {')
patch('steps','color_only: scratch,','color_only: flags&2!=0,')
patch('steps','step.filtered.then_some(6)','u8::try_from(flags>>8).ok().filter(|&n|n!=0).map(Into::into)')
patch('lib','if n % 2 == 1 {','if bindings::gp_pipeline(n as u32,false,false).unwrap()&1!=0 {')
replace('scale','        let mut passes =','        Some(passes)', '''        let mut passes=Vec::new();
        loop {
            let op=crate::bindings::gp_scale_order(passes.len() as u32,size.is_some(),has_hud).unwrap();
            passes.push(match op {
                0=>break,
                1=>ScheduledPass::color(),
                2=>ScheduledPass::color().target(PassTarget::Color("scene",size.unwrap())),
                3=>ScheduledPass::color().named("post").color_only().reads(&["scene"]).effect(0),
                4=>schedule::hud_pass(),
                _=>unreachable!(),
            });
        }
''')
for item,default in [('struct ToneMap','crate::unpack2(&crate::values(2,0,0))'),('enum ToneCurve','ToneMap::default().curve')]:
    start='#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Data)]\npub '+item
    patch('builtins',start,start.replace('Default, ',''))
    with (src/'builtins.rs').open('a') as f:
        print('impl Default for '+item.split()[1]+'{fn default()->Self{'+default+'}}',file=f)
patch('builtins','    #[default]\n','')
