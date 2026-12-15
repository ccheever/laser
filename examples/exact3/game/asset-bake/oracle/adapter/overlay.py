"""Construct a private game workspace. All reference tests stay byte identical."""
import filecmp
import os
from pathlib import Path
import shutil
import subprocess
import sys

root = Path(os.environ['RUST_TREE'])
dst = Path(os.environ['CARGO_TARGET_DIR']) / "integration"
dst.mkdir(exist_ok=True)
s = Path(os.environ['S'])
here = Path(__file__).resolve().parent


def siblings(parent, exclude):
    (dst / parent).mkdir(exist_ok=True)
    for child in (root / parent).iterdir():
        link = dst / parent / child.name
        if child.name not in exclude and not link.is_symlink():
            link.symlink_to(child)


siblings('', {'game', 'target', '.git'})
siblings('game', {'scene-text', 'asset-bake', 'target', 'Cargo.toml', 'Cargo.lock'})
game = dst / 'game'
# Cargo normalizes manifest paths with .. before opening them. A symlink
# here would put the nested look-build manifests under the reference tree.
scene = game / "scene-text"
if scene.is_symlink():
    scene.unlink()
elif scene.exists():
    shutil.rmtree(scene)
shutil.copytree(root/'game/scene-text', scene)
for name in ['Cargo.toml', 'Cargo.lock']:
    shutil.copyfile(root / 'game' / name, game / name)
ref = root / 'game/asset-bake'
crate = game / 'asset-bake'
if crate.exists():
    shutil.rmtree(crate)
shutil.copytree(ref, crate)
src = crate / 'src'
# Keep the generated unsafe bindings isolated from the safe facade.
bridge = game / 'ab_bridge'
bridge.mkdir(exist_ok=True)
(bridge / 'Cargo.toml').write_text("""[package]
name = "ab_bridge"
version = "0.1.0"
edition = "2021"
[lib]
path = "bake.rs"
""")
shutil.copy(s / 'abi/bake.rs', bridge)
shutil.copy(s / 'libbake.a', bridge)
(bridge / "build.rs").write_text("""fn main() {
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=bake");
    println!("cargo:rerun-if-changed=libbake.a");
}
""")
manifest = crate / 'Cargo.toml'
manifest.write_text(manifest.read_text().replace('[dependencies]', '[dependencies]\nab_bridge = { path = "../ab_bridge" }'))
lock = game / 'Cargo.lock'
content = lock.read_text().replace('name = "exact-game-asset-bake"\nversion = "0.1.0"\ndependencies = [',
                                  'name = "exact-game-asset-bake"\nversion = "0.1.0"\ndependencies = [\n "ab_bridge",')
lock.write_text(content.replace('[[package]]', '[[package]]\nname = "ab_bridge"\nversion = "0.1.0"\n\n[[package]]', 1))


def replace(filename, start, end, code):
    path = src / filename
    data = path.read_text()
    i = data.index(start)
    j = data.index(end, i) if end else len(data)
    path.write_text(data[:i] + code + '\n' + data[j:])


shutil.copy(here / "inflate.rs", src)
for path in (ref / 'tests').rglob('*'):
    if path.is_file():
        assert filecmp.cmp(path, crate / path.relative_to(ref), shallow=False)
replace('wav.rs', 'fn le16', None, (here / 'wav.rs').read_text())
shutil.copy(here / 'astc.rs', src)
shutil.copy(here / "png.rs", src)
replace('lib.rs', 'pub fn nearest', '/// A behaviour', (here / 'nearest.rs').read_text())
replace('layout.rs', 'pub fn place', None, (here / 'placement.rs').read_text())
replace('facts.rs','pub fn wav_facts', '#[cfg(test)]', (here / 'facts.rs').read_text())
replace('facts.rs','use crate::wav;', 'use crate::Fault;', '')
replace('settings.rs', '    pub fn resolved', '\n}\n', """
    pub fn resolved(&self) -> Vec<Encoding> {
        use Encoding::*;
        let tags: Vec<u8> = match self {
            Self::Rgba8 => vec![0],
            Self::Single(enc) => vec![*enc as u8],
            Self::Variants(list) => list.iter().map(|&v|v as u8).collect(),
        };
        let mut result = [0;4];
        let n = ab_bridge::ab_resolved(&tags,&mut result).unwrap();
        result[..n as usize].iter().map(|&v|[Rgba8,Astc4x4,Astc8x8,Bc7][v as usize]).collect()
    }
""")
shutil.copy(here/'document.rs',src/'gltf_document.rs')
shutil.copy(here/'json.rs',src/'gltf_json.rs')
shutil.copy(here/'accessor.rs',src/'gltf_accessor.rs')
replace('settings.rs','#[derive(Clone, Debug, PartialEq)]\nenum Tok',None,(here/'settings.rs').read_text())
replace('gltf_animation_budget.rs','use crate::gltf_accessor::Accessor;', 'use crate::gltf_json::Json;', '')
replace('gltf_animation_budget.rs','    pub fn new(',None,(here/'budget.rs').read_text())
replace('model_picture.rs','pub fn transcode_record_to_astc4x4','/// Builds a deduplicated',(here/'transcode.rs').read_text())
replace('compress.rs','/// ASTC 2D LDR block','/// KTX2 12-byte','')
replace('compress.rs','const VK_FORMAT_BC7_UNORM_BLOCK',None,(here/'blocks.rs').read_text()+(here/'ktx.rs').read_text())
replace('compress.rs','use exact_game_asset::model_picture::','/// Monotonic','use exact_game_asset::model_picture::Encoding;')
replace('model_picture.rs','/// Decodes a PNG once','fn picture_fault',(here/'picture.rs').read_text())
replace('model_picture.rs','fn picture_fault','pub fn transcode_record_to_astc4x4','')
replace('model_picture.rs','use exact_game_asset::model_picture::','use exact_game_asset::AssetBundle;', 'use exact_game_asset::model_picture::{self, Encoding};')
replace('model_picture.rs','use exact_game_core::math;','fn picture(bytes:','')
replace('disk.rs','/// A temporary file', '/// A bake on a directory, made','')
replace('disk.rs','pub fn write_dir_between(', '/// Bakes the files under `assets` into',(here/'publish.rs').read_text())
replace('disk.rs','fn read_memo(', '/// A bake on a directory, made',(here/'restore.rs').read_text())
replace('layout.rs','/// The rectangles a picture', '/// A picture to place:',(here/'sheet.rs').read_text())
replace('layout.rs','use exact_game_asset::record::{self,','Rect, Sampling};','use exact_game_asset::record::{')
replace('facts.rs','impl FitContract {', '/// Bakes raw glTF/GLB',(here/'model_facts.rs').read_text())
replace('facts.rs','/// Deterministically scales', 'pub fn wav_facts','')
replace('facts.rs','use exact_game_asset::animation::AnimatedModel;', '/// Geometric and structural', '#[cfg(test)]\nuse exact_game_asset::{animation::AnimatedModel,model::HEADER};')
replace('disk.rs','fn walk(', '/// The memo:',(here/'walk.rs').read_text())
replace('aseprite.rs','fn unsigned(',None,(here/'aseprite.rs').read_text())
replace('aseprite.rs','use std::collections::{BTreeMap, BTreeSet};','mod timing;', 'use std::collections::BTreeMap;')
replace('aseprite/timing.rs','impl Direction {','#[derive(PartialEq)]','')
replace('aseprite/timing.rs','    fn order(', 'fn join_track<',(here/'timing.rs').read_text())
replace('aseprite.rs','    pub(super) fn bind_cells(', '\n}\n',(here/'bind.rs').read_text())
replace('aseprite.rs','use std::collections::BTreeMap;', 'mod timing;', '')
replace('bake.rs','fn kind_of(', 'fn kind_name(', """
fn kind_of(path:&str)->Option<Kind>{
    match ab_bridge::ab_kind(path.as_bytes()).unwrap(){
        1=>Some(Kind::Picture),2=>Some(Kind::Sound),5=>Some(Kind::Model),0=>None,_=>unreachable!()
    }
}
fn fnv1a(bytes:&[u8])->u64{ab_bridge::gd_fnv1a(bytes).unwrap()}
""")
replace('bake.rs','use exact_game_core::data::{encode, fnv1a, Hasher};', 'use std::collections', 'use exact_game_core::data::encode;')
replace('bake.rs','use exact_game_asset::record::{self, Cut, Rect, Sampling};','use exact_game_asset::{Fact', 'use exact_game_asset::record::{self,Rect,Sampling};')
replace('bake.rs','fn hash(bytes:', '/// A name the bake checks:', 'fn hash(bytes:&[u8])->u64{ab_bridge::ga_hash(bytes).unwrap()}')
replace('bake.rs','            let mut h = Hasher::new();','        };\n        work.hashed', """
            ab_bridge::ab_asset_key(shape.as_bytes(),p.as_bytes(),bytes,kind as u32,inputs.hz,packed).unwrap()
""")
replace('bake.rs','        let whole = |m: &&Made|', '            Some(m) => m.clone(),',"""
        let cached=memo.0.get(&key).filter(|m|{
            let clips=m.clips.iter().flat_map(|c|[c.id().0,c.length() as u64]).collect::<Vec<_>>();
            ab_bridge::ab_cached_asset(&m.record,m.digest,&clips,kind as u32,packed,
                seeds.has(Seed::RecordTrusted),seeds.has(Seed::DecodeAll)).unwrap()
        });
        let made=match cached{
""")
replace('bake.rs','                // A sound\'s last byte', '                    clips: model_clips,',"""
                let made=Made{
                    digest:ab_bridge::ab_asset_digest(&mut record,root.as_bytes(),kind as u32,seeds.has(Seed::RootInRecord)).unwrap(),
""")
replace('bake.rs','            let mut key = Hasher::new();','            let made = match cached',"""
            let key=ab_bridge::ab_texture_key(src_bytes,enc as u32,picture.srgb).unwrap();
            work.hashed+=1;
            let cached=memo.0.get(&key).filter(|m|ab_bridge::ab_cached_texture(&m.record,m.digest,enc as u32,picture.srgb,seeds.has(Seed::DecodeAll)).unwrap());
""")
replace('bake.rs','            let w = wav::decode(bytes)', '        }\n        Kind::Picture =>',
        '            Ok((write_sound(bytes,s.pack_pcm.is_some()).map_err(decode)?,[0,0]))')
replace('bake.rs','            let plan = layout::plan(', '        }\n    }\n}\n\n/// The facts the declarations',
        '            layout::write_sheet(bytes,s,sampling,layer,seeds)')
with (src/'bake.rs').open('a') as f:
    f.write((here/'make.rs').read_text())
replace('gltf.rs','fn materials(', 'const IDENTITY:', (here/'materials.rs').read_text())
replace('gltf_accessor.rs','    d: [u32;14],','    pub count:', '    pub(crate) d: [u32;14],')
replace('gltf_motion.rs','fn preflight(', 'fn rest(', (here/'motion.rs').read_text())
replace('gltf.rs','pub(crate) fn nodes(', 'fn transform(', (here/'hierarchy.rs').read_text())
replace('gltf.rs','    if json\n        .get("asset")','    if animated {','''
    let Json(t,text)=&json;
    let animated=match ab_bridge::ab_model_route(t,text).unwrap(){
        0=>false,1=>true,c=>return Err(model_fault(model_error(c))),
    };
''')
replace('gltf.rs','pub(crate) fn geometry(', 'const MODEL_ERRORS:',(here/'geometry.rs').read_text())
replace('gltf.rs','fn transform(',None,'')
replace('lib.rs','            self.fix = format!("write', '        }','''
            let mut dst=Vec::new();
            let len=ab_bridge::ab_suggestion(n.as_bytes(),&mut dst).unwrap();
            dst.resize(len as usize,0);
            ab_bridge::ab_suggestion(n.as_bytes(),&mut dst).unwrap();
            self.fix=String::from_utf8(dst).unwrap();
''')
replace('lib.rs','        let fault = &self.fault;', '    }\n}', '''
        let v=&self.fault;
        let render=|dst:&mut [u8]|ab_bridge::ab_refusal(self.file.as_bytes(),self.line,v.id.as_bytes(),
            v.message.as_bytes(),v.nearest.as_deref().unwrap_or("").as_bytes(),v.fix.as_bytes(),v.nearest.is_some(),dst).unwrap();
        let mut dst=vec![0;render(&mut [])as usize];
        render(&mut dst);
        f.write_str(std::str::from_utf8(&dst).unwrap())
''')
replace('lib.rs','        return self.0 == Some(_seed);','    }\n}', '''
        let selected=self.0.map_or(0,|s|s as u32+1);
        #[cfg(not(debug_assertions))]
        let selected=0;
        ab_bridge::ab_seeded(selected,_seed as u32+1).unwrap()
''')
replace('gltf_animation.rs','    let rows = json', 'fn output_kind(', (here/'read_animation.rs').read_text())
replace('gltf_animation.rs','fn output_kind(', '#[cfg(all(test, debug_assertions))]', '')
with (src/'gltf_animation.rs').open('a') as f:
    f.write('''
fn unpack_key(row:&[u32])->CurveKey{
    let vector=|offset:usize|std::array::from_fn(|j|f32::from_bits(row[offset+j]));
    CurveKey{tick:row[0],interpolation:row[1],value:vector(2),out:vector(6),into:vector(10)}
}
''')
replace('gltf_motion.rs','    let skins = json.get("skins")','    let meshes = json.get("meshes")',(here/'palette.rs').read_text())
replace('gltf_motion.rs','    let meshes = json.get("meshes")','    let mut roots = vec![NONE;',(here/'mesh_skin.rs').read_text())
replace('gltf_motion.rs','    let mut roots = vec![NONE;', '    let mut budget =', '''
    let common_root=ab_bridge::ab_motion_root(&parents,&palette,&bindings,&weights,&mut vec![0;rig.len()]).unwrap();
    let base_bytes=40+baked.record.len()+rig.len()*56+palette.len()*4+bindings.len()*4+weights.len()*4+
        rig.iter().map(|n|n.name.len()).sum::<usize>();
''')
replace('gltf_motion.rs','    let views: Vec<_> = animations','    baked.clips =', (here/'animation_write.rs').read_text())
replace('gltf_motion.rs','        let rest = rest(item, n.matrix)','        rig.push(RigNode {','''
        let Json(t,text)=json;
        let mut bits=[0;10];
        let c=ab_bridge::ab_source_rest(t,text,source as u32,&n.matrix.map(f32::to_bits),&mut bits).unwrap();
        if c!=0{
            let why=match c{
                1=>"export a singular matrix as TRS",
                2=>"node matrix has shear; export a TRS hierarchy",
                8=>"wrong vector length",
                9=>"expected a finite float",
                _=>"expected an array",
            };
            return Err(no("A-model-pose",&format!("nodes[{source}]"),why));
        }
        let [a,b,c,x,y,z,w,d,e,f]=bits.map(f32::from_bits);
        let rest=Pose{translation:Vec3::new(a,b,c),rotation:Quat{x,y,z,w},scale:Vec3::new(d,e,f)};
''')
replace('gltf_motion.rs','fn rest(',None,'')
replace('model_picture.rs','pub fn bake_dual_family(',None,(here/'bundle.rs').read_text())
replace('bake.rs','    let mut groups: Vec<&str> = held','    notes.sort_unstable();',(here/'catalogue.rs').read_text())
replace('bake.rs','        paths: paths.join(', '        facts,','        paths,')
replace('bake.rs','fn facts(inputs:', 'fn write_sound(', '')

# Admission. Keep the original text templates and source locations.
def substitute(old,new):
    p=src/'bake.rs'
    data=p.read_text()
    assert old in data, old
    p.write_text(data.replace(old,new,1))

replace('bake.rs','    let mut by_hash:', '    if !refused.is_empty()', (here/'admission.rs').read_text())
substitute('usize::from(k.clamp(1, 5))','ab_bridge::ab_declaration(k as u32).unwrap() as usize')
replace('bake.rs','            let bit = FACT_NAMES.iter()', '                None => format!("`facts', '''
            let message=match ab_bridge::ab_fact_for(a.kind as u32,a.code,f.as_bytes()).unwrap(){''')
substitute('None => format!("`facts','1 => format!("`facts')
substitute('Some(b) if !fits(b) =>','2 =>')
substitute('Some(_) => continue,\n            };\n            let fix = "ask','_ => continue,\n            };\n            let fix = "ask')
replace('bake.rs','        match assets.get(n.text) {','                let message = format!("names `{}`,', '''
        let have=assets.get(n.text).map(|a|a.0 as u32).unwrap_or(0);
        let whole=set.get(n.text).and_then(|(s,_)|s.whole);
        match ab_bridge::ab_name_for(n.kind as u32,have,whole.is_some(),seeds.has(Seed::MissingUnchecked),
            seeds.has(Seed::KindUnchecked),seeds.has(Seed::WholeUnchecked)).unwrap(){
            1=>{''')
replace('bake.rs','            Some((k, _))\n                if *k != n.kind', '                let message = format!(','''
            2=>{
                let k=&assets[n.text].0;''')
replace('bake.rs','            Some(_) if !seeds.has(Seed::WholeUnchecked)', '                    refused.push(fault.at(n.file, n.line));','''
            code @ (3|4)=>{
                if let Some(fault)=kept(n,whole,code){''')
substitute('whole: Option<&str>) -> Option<Fault>', 'whole: Option<&str>,code:u32) -> Option<Fault>')
substitute('match (n.kind, whole) {','match (code, whole) {')
substitute('(Kind::Picture, Some(w)) =>','(3, Some(w)) =>')
substitute('(Kind::Texture, None) =>','(4, None) =>')
substitute("let (path, name) = n.text.rsplit_once('#')?;", """let pos=ab_bridge::ab_rect_split(n.text.as_bytes()).unwrap();
    if pos==u32::MAX{return None;}
    let (path,name)=(&n.text[..pos as usize],&n.text[pos as usize+1..]);""")
substitute("n.text.rsplit_once('#').map_or(n.text, |(p, _)| p)",'n.text.get(..ab_bridge::ab_rect_split(n.text.as_bytes()).unwrap()as usize).unwrap_or(n.text)')
replace('bake.rs','            let key = |t: &str|', '                let message = format!("names `{a}`', '''
            let mut text=vec![];
            let mut offsets=vec![0];
            for rect in &names{text.extend(rect.as_bytes());offsets.push(text.len()as u32);}
            let code=ab_bridge::ab_rect_name(name.as_bytes(),&text,&offsets,seeds.has(Seed::IdsUnchecked),seeds.has(Seed::RectUnchecked)).unwrap();
            if code==0{return None;}
            if code!=u32::MAX{
                let a=names[code as usize-1];''')
replace('bake.rs','            if names.contains(&name)', '            let message = match names.is_empty()', '')
substitute('        match text(p, b).map(|t| settings::settings(&t)) {','''        let issue=|s:&Settings|ab_bridge::ab_setting_for(*kind as u32,s.pack_pcm.is_some(),s.aseprite.is_some(),s.grid.is_some(),
            !s.rects.is_empty(),s.filter.is_some(),s.whole.is_some(),s.group.as_deref().unwrap_or("start").as_bytes()).unwrap();
        match text(p, b).map(|t| settings::settings(&t)) {''')
replace('bake.rs','            Ok(Ok(Settings {', '                let message = "`pack-pcm`','''            Ok(Ok(s)) if issue(&s)==1=>{
                let line=s.pack_pcm.unwrap();''')
replace('bake.rs','            Ok(Ok(s))\n                if (*kind', '                let message = if *kind', '            Ok(Ok(s)) if issue(&s)==2=>{')
replace('bake.rs','            Ok(Ok(s))\n                if *kind == Kind::Sound', '                let message = "puts a sound', '            Ok(Ok(s)) if issue(&s)==3=>{')
substitute('if s.grid.is_some() || !s.rects.is_empty() || s.whole.is_some() {','if issue(&s)==4 {')
replace('aseprite/timing.rs','fn join_track<','fn collect_sheets(',(here/'layers.rs').read_text())
replace('bake.rs','            let shape = format!(', '        };\n        work.hashed', (here/'shape.rs').read_text())
replace('bake.rs','    let named: BTreeSet<&str>','    let mut images =',(here/'schedule.rs').read_text())
replace('bake.rs','    let mut work = Work::default();', '    let mut held:', '''
    let mut counts=[0;3];
    let (id_list,records):(Vec<_>,Vec<_>)=memo.0.iter().map(|(id,m)|(*id,m)).unzip();
    let lookup=|key|records.get(ab_bridge::ab_memo_slot(&id_list,key).unwrap()as usize).copied();
    let mut made_now=vec![0;named.len()+images.len()*manifest.model_pictures.resolved().len()];
    let mut memo_out=Memo::default();''')
substitute('work.hashed += 1;', '')
substitute('work.hashed+=1;', '')
substitute('memo.0.get(&key)', 'lookup(key)')
substitute('memo.0.get(&key)', 'lookup(key)')
replace('bake.rs','        let made=match cached{','                let mut model_clips', '''
        let action=ab_bridge::ab_work(cached.is_some(),false,false,false,&mut counts).unwrap();
        let made=match action{
            0=>cached.unwrap().clone(),
            1=>{''')
substitute('work.made += 1;\n                made_now.push(made.digest);','assert!(ab_bridge::ab_produced(made.digest,&mut counts,&mut made_now).unwrap());')
substitute('                made\n            }\n        };','                made\n            }\n            _=>unreachable!(),\n        };')
replace('bake.rs','            let sidecar_name = match enc', '            let ktx2 =', '''
            let mut name=vec![0;picture.path.len()+13];
            let n=ab_bridge::ab_picture_filename(picture.path.as_bytes(),enc as u32,picture.srgb,&mut name).unwrap();
            name.truncate(n as usize);
            let sidecar_name=(n!=0).then(||String::from_utf8(name).unwrap());''')
replace('bake.rs','            let made = match cached', '                        crate::model_picture::bake_encoded', '''
            let action=ab_bridge::ab_work(cached.is_some(),true,ktx2.is_some(),rgba_chain.is_some(),&mut counts).unwrap();
            let made=match action{
                0=>cached.unwrap().clone(),
                _=>{
                    let encoded=if action==2{
                        let (name,ktx2_bytes)=ktx2.unwrap();''')
substitute('if rgba_chain.is_none() {\n                            work.decoded += 1;', 'if action==3 {')
substitute('work.made += 1;\n                            made_now.push(digest);','assert!(ab_bridge::ab_produced(digest,&mut counts,&mut made_now).unwrap());')
replace('bake.rs','    for (path, _, _, made) in &held {','    Ok(Baked {',(here/'collect.rs').read_text())
replace('gltf.rs','        format!(\n            "{}#{}"', '\n    }', '''
        let mut bytes=vec![0;self.path.len()+13];
        let n=ab_bridge::ab_picture_filename(self.path.as_bytes(),4,self.srgb,&mut bytes).unwrap();
        bytes.truncate(n as usize);
        String::from_utf8(bytes).unwrap()''')
with (src/'bake.rs').open('a') as f:
    f.write((here/'simulation.rs').read_text())

replace('aseprite/timing.rs','fn collect_sheets(', 'pub(crate) fn clips(', (here/'timelines.rs').read_text())
replace('aseprite/timing.rs','use std::collections::{btree_map::Entry, BTreeMap};','#[derive(Clone, Copy','')

replace('bake.rs','    let file = |name: &str| {','    let text = |p:', '''
    let index=FileIndex::new(&inputs.files);
    let file=|name:&str|{
        let i=index.raw.get(index.slot(&index.raw,name))?;
        Some(&inputs.files[*i as usize].1[..])
    };''')
replace('bake.rs','    let assets: BTreeMap<','        let Some((kind, _)) = assets.get(target)', '''
    let assets=Slots{index:&index,values:index.assets.iter().map(|i|{
        let (p,b)=&inputs.files[*i as usize];
        Some((kind_of(p).unwrap(),&b[..]))
    }).collect()};
    let mut set=Slots::new(&index);
    let mut sheets=Slots::new(&index);
    for entry in index.imports.chunks_exact(2){
        let (p,b)=&inputs.files[entry[0] as usize];
        let target=&p[..entry[1] as usize];''')
substitute('assets: &BTreeMap<&str, (Kind, &[u8])>','assets: &Slots<(Kind, &[u8])>')
substitute('set: &BTreeMap<&str, (Settings, String)>','set: &Slots<(Settings, String)>')
substitute('    let mut images = BTreeSet::new();','    let mut refs_pending = Vec::new();')
substitute('                    images.insert(picture);','                    refs_pending.push(picture);')
replace('bake.rs','    let mut notes: Vec<String> = (assets.keys())','    let mut counts=[0;3];','''
    let images=image_order(&refs_pending);
    let selected=index.mark(named.iter().copied());
    let marked=index.mark(named.iter().copied().chain(images.iter().map(|p|p.path.as_str())));
    let notes=index.notes(root,&marked);''')
replace('bake.rs','    notes.sort_unstable();','        inputs.hz,','''
    let mut clips=crate::aseprite::clips(
        sheets.values.into_iter().zip(selected).filter_map(|(s,flag)|s.filter(|_|flag!=0)),''')
with (src/'bake.rs').open('a') as f:
    f.write((here/'sources.rs').read_text())

replace('disk.rs','    let mut files = Vec::new();','/// Writes a prepared bake into',(here/'prepare.rs').read_text())
replace('disk.rs','    write_dir(out, prepare_dir(',None,'    directory(assets,out,declared,named,hz,seeds,true)\n}')
replace('settings.rs','    fn default() -> Manifest {','type Errors =','    fn default()->Manifest{manifest("").unwrap()}\n}\n')
replace('bake.rs','        String::from_utf8(b.to_vec()).map_err(', '    };\n    let faults_at', '''
        if !ab_bridge::gd_utf8(b).unwrap(){return Err(fault.at(at(p),0));}
        Ok(String::from_utf8(b.to_vec()).unwrap())''')
replace('bake.rs','    let mut picture_joint_keys:', '    let mut extra_records:', '''
    let mut picture_keys=vec![Vec::<u64>::new();held.len()];
    let mut raw=Vec::<u64>::new();''')
replace('bake.rs','        if failed || made_variants.is_empty()', '    if !refused.is_empty()', (here/'variants.rs').read_text())
substitute('    let mut memo_out=Memo::default();','    let mut updates=Vec::new();')
for _ in range(2):
    substitute('memo_out.0.insert(key, made.clone());','updates.push((key,made.clone()));')
substitute('    let count=held.len();','''
    let memo_ids=updates.iter().map(|r|r.0).collect::<Vec<_>>();
    let mut selection=vec![0;updates.len()];
    let n=ab_bridge::ab_commit_memo(&memo_ids,&mut selection,&mut vec![0;updates.len()]).unwrap();
    let memo_out=Memo(selection[..n as usize].iter().map(|&i|updates[i as usize].clone()).collect());
    let count=held.len();''')

# K determines the next job, including the two refusal barriers.
replace('bake.rs','    if !refused.is_empty() {','    let mut ranges=', '''
    let mut job=[0;5];
    if !refused.is_empty(){
        assert_eq!(ab_bridge::ab_next_job(&[],0,0,true,false,&mut job).unwrap(),8);
        return Err(refused);
    }''')
replace('bake.rs','    for path in named','        let refs = crate::gltf::references', '''
    let kinds=named.iter().map(|p|assets.get(p).map_or(0,|a|a.0 as u32)).collect::<Vec<_>>();
    let next=|job:&mut [u32],pictures:usize,variants:usize,refused:bool,failed:bool|
        ab_bridge::ab_next_job(&kinds,pictures as u32,variants as u32,refused,failed,job).unwrap();
    loop{
        match next(&mut job,0,0,!refused.is_empty(),false){
            1=>{},
            2=>break,
            8=>return Err(refused),
            _=>unreachable!(),
        }
        let path=&named[job[4]as usize];''')
replace('bake.rs','    if !refused.is_empty() {','    let images=image_order','')
replace('bake.rs','    for p in &named {','        let (s, _) = set.get(p)', '''
    loop{
        let op=next(&mut job,0,0,!refused.is_empty(),false);
        if op==5{break}
        assert!(matches!(op,3|4));
        let p=&named[job[4]as usize];
        let &(kind,bytes)=assets.get(p).unwrap();''')
substitute('let made = if kind == Kind::Model {','let made = if op==4 {')
substitute('    for picture in &images {','''
    let picture_job=|job:&mut[u32],refused,failed|next(job,images.len(),picture_encodings.len(),refused,failed);
    loop{
        match picture_job(&mut job,!refused.is_empty(),false){
            6=>{},
            8=>return Err(refused),
            9=>break,
            _=>unreachable!(),
        }
        let picture=images[job[4]as usize];''')
substitute('        for &enc in &picture_encodings {','''
        loop{
            match picture_job(&mut job,!refused.is_empty(),failed){
                7=>{},
                10=>break,
                _=>unreachable!(),
            }
            let enc=picture_encodings[job[4]as usize];''')
for pad in [36,28]:
    substitute('failed = true;\n'+' '*pad+'break;', 'failed = true;\n'+' '*pad+'continue;')
replace('bake.rs','    if !refused.is_empty() {','    let memo_ids=','')

# Remove the source imports whose users have been replaced in the
# scratch crate. Keep the unmodified original modules in the oracle.
replace('aseprite/timing.rs','use exact_game_clips::','#[derive(Clone, Copy','use exact_game_clips::Clip;')
replace('bake.rs','use crate::layout::','use std::rc::Rc;', '''use crate::layout;
use crate::settings::{self,Manifest,Settings};
use crate::{nearest,Fault,Refusal,Seed,Seeds};
use exact_game_asset::record::Sampling;
use exact_game_asset::{Kind,FACT_NAMES};
use exact_game_core::authoring::Asset;
use std::collections::BTreeMap;''')
replace('bake.rs',"/// The layout's own version",'/// What a bake reads.', '')
substitute('fn fnv1a(bytes:&[u8])->u64{ab_bridge::gd_fnv1a(bytes).unwrap()}','')
substitute('let mut clips=crate::aseprite::clips(', 'let clips=crate::aseprite::clips(')
replace('gltf.rs','use crate::gltf_accessor::Accessor;', '/// A flattened model', '''use crate::gltf_json::{Json,Result};
use crate::Fault;
use exact_game_asset::model::{Material,Node};''')
replace('gltf.rs','const IDENTITY:', 'pub(crate) type Hierarchy','')
replace('gltf_animation.rs','use crate::gltf_accessor::Accessor;', '#[path = "gltf_animation_budget.rs"]','''use crate::gltf_json::Json;
use crate::Fault;
use exact_game_asset::animation::{CurveKey,RigNode};
use exact_game_clips::Clip;''')
replace('gltf_animation_budget.rs','use exact_game_asset::model::MAX_BYTES;', 'pub(crate) struct Budget', '')
replace('gltf_motion.rs','use crate::gltf_accessor::Accessor;', 'use exact_game_core::math::','''use crate::gltf_json::Json;
use crate::Fault;
use exact_game_asset::animation::RigNode;''')
replace('model_picture.rs','use exact_game_asset::model_picture::','use exact_game_asset::AssetBundle;', 'use exact_game_asset::model_picture::Encoding;')
replace('layout.rs','fn settings_fault(', 'fn flags(', '')
