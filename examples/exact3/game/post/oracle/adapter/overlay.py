"""Stage a disposable workspace. Patch production bodies only."""
import os, json, shutil, sys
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
