import os,shutil,hashlib
from pathlib import Path
base=Path(__file__).resolve().parent
root=Path('text/coretext')
src=root/'src'
original=Path(os.environ['RUST_TREE'])/root
for f in (original/'src').rglob('*.rs'):
    shutil.copyfile(f,root/f.relative_to(original))
def read(name): return (base/name).read_text()
def replace(file,start,stop,body):
    path=src/file
    text=path.read_text()
    a=text.index(start)
    b=text.index(stop,a+len(start)) if stop else len(text)
    path.write_text(text[:a]+body+'\n'+text[b:])
replace('ffi.rs','    pub fn fill(&mut self, s: &str)',None,read('utf.rs'))
replace('certify.rs','//! Fail-closed','#[cfg(test)]\nmod tests',read('certify.rs'))
(src/'certify/tables.rs').unlink()
abi=Path(os.environ['CT_ABI'])
lib='ct_'+hashlib.sha256((abi/'libct.a').read_bytes()).hexdigest()[:16]
shutil.copyfile(abi/'libct.a',abi/('lib'+lib+'.a'))
build=lib+'.rs'
(root/'Cargo.toml').write_text((original/'Cargo.toml').read_text().replace('[package]',f'[package]\nbuild = "{build}"'))
(root/build).write_text('''fn main() {
    println!("cargo:rerun-if-env-changed=CT_ABI");
    if std::env::var("CARGO_CFG_TARGET_VENDOR").as_deref()!=Ok("apple"){return;}
    let dir=std::env::var("CT_ABI").unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=CT_LIBRARY");
    println!("cargo:rerun-if-changed={dir}/libCT_LIBRARY.a");
}'''.replace('CT_LIBRARY',lib))
def shape(a,b,body): replace('shaper.rs',a,b,body)
shape('pub(super) fn coalesce_script_core','#[derive(Default)]\npub struct CoreTextShaper','''
fn is_western_typography_punct(c:char)->bool{k::ct_char(c as u32).unwrap()&1!=0}
''')
shape('fn snap_x_offset','impl CoreTextShaper {','''
fn snap_x_offset(x:f64)->f32{k::ct_snap(x).unwrap()}

fn is_safe_ltr_space_edge_neighbor(c:char)->bool{k::ct_char(c as u32).unwrap()&4!=0}
fn is_cjk_punct_outside(c:char)->bool{k::ct_char(c as u32).unwrap()&8!=0}
fn is_cjk_compressible_edge(c:char)->bool{k::ct_char(c as u32).unwrap()&16!=0}
fn is_safe_fallback_neighbor(c:char,rtl:bool)->bool{k::ct_char(c as u32).unwrap() & (if rtl{64}else{32})!=0}
''')
shape('        if req.target.is_empty()', '        if let Some(ch) = single_char', '''
        let Ok([a,b,c,d])= <[u32;4]>::try_from([req.target.start,req.target.end,req.context.start,req.context.end].map(u32::try_from).into_iter().collect::<Result<Vec<_>,_>>().unwrap_or_default()) else {return empty(req.font);};
        let flags=k::ct_shape(req.paragraph.as_bytes(),a,b,c,d,req.font.size().to_bits(),req.level.0.into()).unwrap();
        if flags==0{return empty(req.font);}
        let single_char=(flags&8!=0).then(||char::from_u32(flags>>4).unwrap());
''')
shape('        let rtl = req.level.0 & 1 == 1;', '        if is_isolated && single_char', '        let rtl=flags&4!=0;')
shape('                let advances_sum:', '            } else {\n                glyphs = vec![];', '''
                let (p,_,clean)=pen_row(width,None,rtl,&self.scratch.positions,&self.scratch.advances);
                single_clean_run=clean;
                glyphs=p.into_iter().enumerate().map(|(i,(pen,advance))|Glyph{
                    id:self.scratch.glyphs[i].into(),advance:advance as f32,
                    x_offset:snap_x_offset(self.scratch.positions[i].x-pen),
                    y_offset:self.scratch.positions[i].y as f32,
                    cluster:(req.context.start+self.scratch.utf16.byte(self.scratch.indices[i])) as u32
                }).collect();
''')
shape('        found.sort_by_key(', '        if text.len() <= MAX_FALLBACK_WINDOW_BYTES',read('fallback.rs'))
shape('                    let advances_sum:', '                }\n                monotone(&mut gs', '''
                    let (p,next,clean)=pen_row(width,group_start_pen,first_rtl,&self.scratch.positions,&self.scratch.advances);
                    if group_len==1{single_clean=clean;}
                    for (i,(pen,advance)) in p.into_iter().enumerate(){
                        gs.push(Glyph{id:self.scratch.glyphs[i].into(),advance:advance as f32,
                            x_offset:snap_x_offset(self.scratch.positions[i].x-pen),
                            y_offset:self.scratch.positions[i].y as f32,
                            cluster:self.scratch.utf16.byte(self.scratch.indices[i]).saturating_sub(os) as u32});
                    }
                    group_start_pen=Some(next);
''')
shape('        let mut boundaries = Vec::with_capacity(tokens.len() * 2);','        Some(Segmentation {','''
        let pairs:Vec<_>=tokens.iter().flat_map(|t|[t.location as u64,t.length as u64]).collect();
        let utf=&self.scratch.utf16;
        let mut raw=vec![0;pairs.len()];
        let n=k::ct_token_ranges(&pairs,&utf.bytes,utf.units.len() as u32,&mut raw).unwrap();
        assert_ne!(n,u32::MAX);
        let n=n as usize;
        let boundaries=raw[..n].iter().map(|&x|x as usize).collect();
''')
shape('        let (cert, ct_font) = self.fonts.face_cert(font_id);\n        if matches!(cert.safety, FaceSafety::Unsafe) {\n            return None;', '/// Each glyph', read('ltr.rs'))
shape('pub(crate) fn pens(',None,read('pens.rs'))
def word(a,b,body): replace('shaper/word_cache.rs',a,b,body)
word('#[derive(Default)]\npub(super) struct WordCache','impl CoreTextShaper {',read('cache.rs'))
word('        // Pass 1: validate every word','            self.scratch.utf16.fill(&batch_str);','''
        let bytes=slice.as_bytes();
        let mut batch=vec![0;bytes.len()];
        let n=k::ct_batch(bytes,&key.raw(),&self.word_cache.index,sp_self_safe,&mut batch).unwrap();
        if n==u32::MAX{return None;}
        let sp_glyph=self.verified_space_glyph(key,sp_gid)?;
        if n!=0 {
            let batch_str=std::str::from_utf8(&batch[..n as usize]).unwrap();
''')
def swap(file,before,after,count=1):
    path=src/file
    text=path.read_text()
    assert text.count(before)==count,(file,before,text.count(before))
    path.write_text(text.replace(before,after))
w='shaper/word_cache.rs'
swap(w,'        let bucket = self.word_cache.buckets.get(&key)?;','')
swap(w,'bucket.get(&slice[ws..i])','self.word_cache.get(&key,&slice[ws..i])',2)
swap(w,"""if slice.is_empty()
            || slice.len() > MAX_CACHED_WORD_BYTES
            || slice.as_bytes().contains(&b' ')
        {""","if !k::ct_word_ok(slice.as_bytes()).unwrap() {",2)
def fonts(a,b,body): replace('fonts.rs',a,b,body)
fonts('        let want_w =', '        let source = best.source.clone();','''
        let rows:Vec<_>=specs.iter().flat_map(|f|[u32::from(f.weight),u32::from(f.weight_max),u32::from(f.italic)]).collect();
        let best=specs.get(k::ct_best(&rows,weight.into(),italic).unwrap() as usize)?;
''')
fonts('            let rel = source.trim_start_matches','            let full = res.join(rel);','''
            let rel=&source[k::ct_resource(source.as_bytes()).unwrap() as usize..];
''')
fonts('        let compact: String','    pub(crate) fn resolve_font(','''
        let mut candidate=vec![0;name.len()+16];
        for i in 0.. {
            let n=k::ct_candidate(name.as_bytes(),bold,italic,i,&mut candidate).unwrap();
            if n==u32::MAX {break;}
            if let Some(id)=self.named(std::str::from_utf8(&candidate[..n as usize]).unwrap()){return Some(id);}
        }
        let font=CtFont::named(&CfString::of(name),16.)?;
        let ps=font.postscript_name();
        if !k::ct_family(name.as_bytes(),ps.as_bytes(),self.faces[0].name.as_bytes()).unwrap(){return None;}
        if let Some(i)=self.faces.iter().position(|f|f.name==ps){return Some(FontId(i as u32));}
        Some(self.push(ps,font))
    }
''')
fonts('        let bold = weight >= 600;', '            let key = (stack, italic, bold);','''
        let plan=k::ct_face_plan(base.0,weight.into()).unwrap();
        let bold=plan&65536!=0;
        let italic=plan&131072!=0;
        if plan>>24==2 {
            let stack=plan as u16;
''')
fonts('        if let Some((family, italic)) = base.generic_spec()','        if base.0 == 0 && bold {','''
        if plan>>24==1 {
            let slot=plan as u16 as usize;
            if let Some(idx)=self.generic_faces[slot]{return FontId(idx).at_size(size);}
            let mut name=[0;64];
            let mut i=0;
            let id=loop {
                let n=k::ct_generic(slot as u32,i,&mut name).unwrap();
                if n==0{break if bold{self.resolve_font(FontId(0),size,weight).0}else{0};}
                if let Some(id)=self.named(std::str::from_utf8(&name[..n as usize]).unwrap()){break id.0;}
                i+=1;
            };
            self.generic_faces[slot]=Some(id);
            return FontId(id).at_size(size);
        }
''')
fonts('        text.bytes().all(|b| {','    pub(crate) fn intern(','''
        k::ct_covers(&mask,text.as_bytes()).unwrap()
    }
''')
fonts('        let [ascent, descent, leading, x_height]', '        self.metrics_cache.insert', '''
        let values=self.font(id).metrics().map(f64::to_bits);
        let mut bits=[0;7];
        assert!(k::ct_metrics(&values,&mut bits).unwrap());
        let [ascent,descent,line_gap,x_height,alphabetic_baseline,ideographic_baseline,hanging_baseline]=bits.map(f32::from_bits);
        let metrics=FontMetrics{ascent,descent,line_gap,x_height,alphabetic_baseline,ideographic_baseline,hanging_baseline};
''')
def types(a,b,body):replace('typesetter.rs',a,b,body)
types('fn unit(px:', 'fn whole(',read('wrap.rs'))
types('        let indent = if self.start', '        let range = CFRange {','''
        let units:Vec<_>=utf16.units.iter().copied().map(u32::from).collect();
        let length=units.len() as CFIndex;
        let (typesetter,from)=(&self.typesetter,self.start);
        let mut v=[0;4];
        let start=k::ct_begin(&units,from as u32,self.collapses,rtl,left,available,self.indent,
             ask.unwrap_or_default(),ask.is_some(),&mut v).unwrap() as CFIndex;
        let [indent,width,offset,ask]=v.map(f64::from_bits);
        let count=match wrap{
            Wrap::Word=>typesetter.suggest_line_break(start,ask,offset),
            Wrap::Cluster=>typesetter.suggest_cluster_break(start,ask,offset),
            Wrap::Never=>0,
        };
        let end=k::ct_break(&units,start as u32,count as i64,*wrap==Wrap::Never).unwrap();
        let hard=flow.cells[flow.index(utf16.byte(end as CFIndex-1))].is_forced_break();
        let end=k::ct_tail(&units,end,limit.unwrap_or(length) as u32,
            *wrap==Wrap::Never || self.trailing==Trailing::Keep,hard).unwrap() as CFIndex;
''')
types('        let ink = advance - space;', '        // The first byte of the removed','''
        let mode=match self.trailing{Trailing::Keep=>2,Trailing::Hang=>1,Trailing::Remove=>0};
        assert!(k::ct_space(advance,space,width,mode,last,&mut v).unwrap());
        let [ink,mut used,trailing,retained]=v.map(f64::from_bits);
''')
types('        let over = ink + hyphen_advance', '        let Text {\n            flow,\n            utf16,\n            metrics,','''
        let Text {flow,utf16,..}=&self.text;
        let trim=flow.byte(cells.end-spaces);
        let values:Vec<_>=runs.iter().flat_map(|r|r.indices.iter().zip(&r.advances))
            .flat_map(|(&i,a)|[utf16.byte(i) as u64,i as u64,a.width.to_bits()]).collect();
        let next=k::ct_retry(ink,hyphen_advance,width,ask,tries.into(),(end-start) as u32,
            self.text.wrap==Wrap::Never,trim as u64,&values).unwrap();
        if next>0.{return self.line(left,available,Some(next),tries+1,limit);}
        let fits=next<0.;
''')
types('        let free = (width - used', '        // Core Text places the white','''
        let origin=k::ct_origin(left,indent,width,used,retained,self.align as u32,rtl).unwrap();
''')
types('        let mut probe = unit(strut', '        Ok(Some(line))',read('bands.rs'))
word('        // Pass 2: assemble exact glyphs', '        Some(ShapedRun {',read('assemble.rs'))
word('        if glyphs.is_empty() || slice.is_empty()', '    /// Caches an exact isolated',read('harvest.rs'))
word('        let mut glyphs = Vec::with_capacity(cached.glyphs.len());', '        Some(ShapedRun {', '''
        let mut glyphs=vec![];
        let mut flags=vec![];
        let any=emit_packet(&cached,target_start,false,&mut glyphs,&mut flags)?;
        let safety_bits=k::ct_publish_flags(flags.len() as u32,any).unwrap().then(||flags.into_iter().map(|x|x!=0).collect::<Vec<_>>());
''')
word('        let mut copy = Vec::with_capacity(shaped.glyphs.len());','        let safe_interior = extract_safe_interior', '''
        let copy=rebased(&shaped.glyphs,target_start,true);
''')
shape('    fn try_reuse_fallback(', 'impl Shaper for CoreTextShaper', read('reuse.rs'))
# Observe completed calls, after the ABI status has been checked.
import re
abi=Path(os.environ['CT_ABI'])
bindings=(abi/'ct.rs').read_text()
symbols=[]
def observe(m):
    name=m[2]
    symbols.append(name)
    return m[1]+f'    super::completed("{name}",{len(symbols)-1});\n'
bindings=re.sub(r'(?ms)(^pub fn (ct_\w+)\([^}]*?\n.*?^    LaserError::from_status\(st\)\?;\n)',observe,bindings)
bindings, inserted = re.subn(r'(?m)^pub fn (ct_\w+)\([^\n]*\{\n',
    lambda m:m[0]+f'    if super::skip("{m[1]}") {{ return Err(LaserError::ContractViolation); }}\n',bindings)
assert inserted == len(symbols)
assert len(symbols)==len(re.findall(r'^pub fn ct_',bindings,re.M))<=128
def observe_method(m):
    name=m[2]
    symbols.append(name)
    skip=f'        if super::skip("{name}") {{ return Err(Error::Trap); }}\n'
    return m[1]+skip+m[3]+f'        super::completed("{name}",{len(symbols)-1});\n'
methods=re.findall(r'^    pub fn r#(ct_\w+)\(',bindings,re.M)
bindings=re.sub(r'(?ms)(^    pub fn r#(ct_\w+)\([^\n]*\{\n)(.*?^        status\(\(pair >> 32\) as u32\)\?;\n)',observe_method,bindings)
assert methods and symbols[-len(methods):]==methods and len(set(symbols))==len(symbols)<=128
(abi/'observed.rs').write_text(bindings+'\n'+read('trace.rs'))
swap('ffi.rs','"/ct.rs"','"/observed.rs"')
types('        if !flow.edges.is_empty()', '        let face = |style:', '''
        let mut utf16=Utf16::new(&flow.text);
        let cells:Vec<_>=flow.cells.iter().enumerate().flat_map(|(idx,c)|
            [utf16.unit(c.byte()) as u32,flow.style(idx) as u32,
             (c.is_atomic()||c.is_empty_inline()) as u32|((c.is_forced_break() as u32)<<1)]).collect();
        let mut raw:Vec<_>=utf16.units.iter().copied().map(u32::from).collect();
        let mut spans=vec![0;cells.len()];
        let n=k::ct_prepare(&cells,!flow.edges.is_empty(),&mut raw,&mut spans).unwrap();
        if n==u32::MAX{return Err(Refusal("inline box"));}
        for (dst,w) in utf16.units.iter_mut().zip(raw){*dst=w as u16;}
''')
types('        let mut start = 0;', '        // CSS tab stops','''
        for span in spans[..n as usize].chunks_exact(3){
            let style=&styles[span[0] as usize];
            let range=CFRange{location:span[1] as CFIndex,length:(span[2]-span[1]) as CFIndex};
            let mut fonts=self.fonts();
            let (font,tag)=fonts.font_and_lang(face(style),style.lang);
            string.set_font(range,font);
            if let Some(tag)=tag{string.set_language(range,tag);}
        }
''')
swap('typesetter.rs','whitespace::phase_two(styles[0].white_space)','match k::te_phase_two(styles[0].white_space as u32).unwrap(){1=>Trailing::Hang,2=>Trailing::Keep,_=>Trailing::Remove}')
swap('typesetter.rs','whitespace::collapses(styles[0].white_space)','k::te_collapses(styles[0].white_space as u32).unwrap()')
types('        let soft = |cell:', '        let mut levels = vec![None;', '''
        let codes:Vec<_>=flow.cells.iter().map(|c|if c.is_soft_hyphen(){2}else{u8::from(c.ch()==' ')}).collect();
        let selected=k::ct_soft(&codes,cells.start as u32,cells.end as u32).unwrap();
        if selected==u64::MAX{return None;}
        let cell=selected as u32 as usize;
        let after=(selected>>32) as usize;
        if after==0{return Some(cell);}
''')
types('            let past = runs', '                return self.line(left, available, Some(ask)', '''
            let tabs:Vec<_>=runs.iter().flat_map(|r|r.indices.iter().zip(r.positions.iter().zip(&r.advances)))
                .flat_map(|(&idx,(p,a))|[idx as u64,p.x.to_bits(),a.width.to_bits()]).collect();
            let tab=k::ct_tab(&units,&tabs,first as u32,start as u32,width).unwrap();
            if tab!=u32::MAX{
                let tab=tab as CFIndex;
''')
types('        let mut face = metrics[0];','        let origin=k::ct_origin', '''
        let mut faces=metrics[0].map(f64::to_bits).to_vec();
        if metrics.len()>1{
            for idx in cells.clone(){faces.extend(metrics[flow.style(idx)].map(f64::to_bits));}
        }
        assert!(k::ct_box(&faces,self.line_height.is_some(),self.line_height.unwrap_or_default(),&mut v).unwrap());
        let [height,baseline,_,_]=v.map(f64::from_bits);
''')
types('        let mut starts: Vec<_> = starts.collect();','        // Core Text does not set the hyphen.', '''
        let mut starts:Vec<u32>=starts.map(|x|x as u32).collect();
        let glyph_starts:Vec<_>=glyphs.iter().map(|g|g.glyph.cluster).collect();
        let mut ends=vec![0;glyph_starts.len()];
        let source:Vec<_>=cells.clone().map(|i|{
            let r=flow.source(i);
            k::CtSource{byte:flow.cells[i].byte() as u32,first:r.start as u32,last:r.end as u32}
        }).collect();
        let mut spans=vec![0;2*glyphs.len()];
        assert!(k::ct_sources(&source,&mut starts,&glyph_starts,visible as u32,&mut ends,&mut spans).unwrap());
        for (glyph,r) in glyphs.iter_mut().zip(spans.chunks_exact(2)){
            glyph.source=r[0] as usize..r[1] as usize;
        }
''')
types('        let letter = shown.and_then(', '        if let Some(((id, font, advance), idx))',read('place.rs'))
types('        text_ranges.sort_by_key(', '        let record = Line {',read('intervals.rs'))
with (src/'ffi.rs').open('a') as f:
    f.write('mod slots { use super::k;\n'+read('slots.rs')+'\n}\npub(crate) use slots::{find_name, Slots};\n')
for field in ['sized','attrs_cache','met']:
    swap('fonts.rs',field+': HashMap<',field+': Slots<')
    swap('fonts.rs',field+': HashMap::new()',field+': Slots::default()')
fonts('        if let Some(i) = self.faces.iter().position(|f| f.name == name)', '    pub(crate) fn lang_tag', '''
        let i=find_name(name,self.faces.iter().map(|f|f.name.as_str()));
        if i<self.faces.len(){return Some(FontId(i as u32));}
        let font=CtFont::named(&CfString::of(name),16.)?;
        k::ct_named(name.as_bytes(),font.postscript_name().as_bytes()).unwrap().then(||self.push(name.into(),font))
    }
    pub fn lang(&mut self,tag:&str)->Lang{
        let i=find_name(tag,self.langs.iter().map(|l|l.0.as_str()));
        if i==self.langs.len(){self.langs.push((tag.into(),CfString::of(tag)));}
        Lang(i as u32+1)
    }
''')
swap('fonts.rs','        let font=CtFont::named(&CfString::of(name),16.)?;\n        let ps=', '''        if !k::ct_family_possible(name.as_bytes()).unwrap(){return None;}
        let font=CtFont::named(&CfString::of(name),16.)?;
        let ps=''')
swap('fonts.rs','if id.generic_spec().is_some() || id.custom_stack_spec().is_some() {','if k::ct_face_plan(id.0,400).unwrap()>>24!=0 {')
fonts('            let sized = if id.0 == 0 {','            self.sized.insert', '''
            let sized=match k::ct_size_request(id.0,self.emphasized_face.unwrap_or(u32::MAX),self.faces.len() as u32).unwrap(){
                1=>CtFont::system_emphasized(size),
                2=>self.faces[id.0 as usize].font.sized(size),
                _=>CtFont::system(size),
            };
''')
fonts('        let face = match self.faces.iter().position', '        let id = face.at_size', '''
        let slot=find_name(&name,self.faces.iter().map(|f|f.name.as_str()));
        let face=if slot<self.faces.len(){FontId(slot as u32)}else{self.push(name,font.clone())};
''')
swap('shaper.rs','single_char_cache: HashMap<','single_char_cache: Slots<')
shape('            if self.single_char_cache.len() >= MAX_SINGLE_CHAR_CACHE', '            let mut template = shaped.clone();','')
swap('shaper.rs','cascade_chars: HashMap<(FontId, Lang), HashMap<char, FontId>>','cascade_chars: Slots<(FontId, Lang, u32), FontId>')
swap('shaper.rs','cascade_scripts: HashMap<(FontId, Lang, CoalesceScript), Option<FontId>>','cascade_scripts: Slots<(FontId, Lang, u32), Option<FontId>>')
shape('            let map = self.cascade_chars.entry', '        out\n    }\n    fn word_boundaries', '''
            let mut lessons=vec![0;2*text.len()];
            let n=k::ct_lessons(text.as_bytes(),&reply[..2*count],encode(requested),&mut lessons).unwrap();
            for pair in lessons[..n as usize].chunks_exact(2){
                let font=decode(pair[1]);
                let key=(requested,lang,pair[0] as u32);
                if k::ct_learn(true,self.cascade_chars.face(&key).is_some(),false).unwrap()==1{
                    self.cascade_chars.learn(key,Some(font));
                }
                if let Some(script)=((pair[0]>>32) as u32).checked_sub(1){
                    let key=(requested,lang,script);
                    let old=self.cascade_scripts.face(&key);
                    match k::ct_learn(false,old.is_some(),old==Some(Some(font))).unwrap(){
                        1=>self.cascade_scripts.learn(key,Some(font)),
                        2=>self.cascade_scripts.learn(key,None),
                        _=>()
                    }
                }
            }
        }
''')
swap(w,'        let has_char_map = self.cascade_chars.contains_key(&(requested, lang));','')
word('                let f = if let Some(exact) = has_char_map', '                    exact\n', '''
                let f=if let Some(exact)=self.cascade_chars.get(&(requested,lang,ch as u32)).copied(){
''')
swap(w,'self.cascade_scripts.get(&(requested, lang, sg))','self.cascade_scripts.get(&(requested, lang, sg as u32))')
word('        if text.len() > MAX_FALLBACK_WINDOW_BYTES {', '        let cf_str = CfString::new(&self.scratch.utf16.units);',read('cascade.rs'))
swap('typesetter.rs','!hidden(cell.ch())','!k::te_hidden(cell.ch() as u32).unwrap()')
swap('typesetter.rs','why.shows(through, available)','k::te_shows(why as u32,through,available).unwrap()')
types('        if let Some((_, width)) = set(&last.font, &before)', '    /// The line from',read('hyphen.rs'))
word('        let mut g_idx = 0usize;', '        if g_idx != all_glyphs.len()',read('partition.rs'))
swap(w,'if !is_partial && self.word_cache.len() + extracted.len() >= MAX_WORD_CACHE_ENTRIES {','if k::ct_pressure(self.word_cache.len() as u32,extracted.len() as u32,is_partial).unwrap(){')
word('            if cached.font == key.font','        let sp_req = ShapeRequest', '''
            return k::ct_space_valid(g.id,sp_gid.into(),g.x_offset.to_bits(),g.y_offset.to_bits(),g.advance.to_bits(),cached.font==key.font).unwrap().then_some(*g);
        }
''')
word('        if shaped.font == key.font','    /// Attempts to assemble', '''
        k::ct_space_valid(g.id,sp_gid.into(),g.x_offset.to_bits(),g.y_offset.to_bits(),g.advance.to_bits(),shaped.font==key.font).unwrap().then_some(*g)
    }
''')
for indent,field,after in [(12,'batch_glyphs','            monotone(&mut batch_glyphs,'),(8,'all_glyphs','        // Partition the single CTRun')]:
    word(' '*indent+'let advances_sum: f64 =',after,'''
        let (pens,_,clean)=pen_row(width,None,false,&self.scratch.positions,&self.scratch.advances);
        if !clean{return None;}
        let mut FIELD:Vec<_>=pens.into_iter().enumerate().map(|(i,(pen,advance))|Glyph{
            id:self.scratch.glyphs[i].into(),advance:advance as f32,
            x_offset:snap_x_offset(self.scratch.positions[i].x-pen),y_offset:self.scratch.positions[i].y as f32,
            cluster:self.scratch.utf16.byte(self.scratch.indices[i]) as u32
        }).collect();
'''.replace('FIELD',field))
# Drop unused scratch and imports that only served the replaced algorithms.
shape('/// Maximum number of cached isolated','#[derive(Default)]\nstruct ShapeScratch','')
shape('    overhang_batch: Vec<CGGlyph>,','}\n\nstruct CachedFallbackRun','')
swap('shaper.rs','certify::{is_safe_cjk_or_kana_slice, is_safe_space_neighbor, is_safe_thai_base, FaceSafety}','certify::FaceSafety')
shape('fn is_cjk_punct_outside(', 'fn is_cjk_compressible_edge(', '')
word('/// Maximum total certified words','#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]','')
swap(w,'let mut all_glyphs:Vec<_>', 'let all_glyphs:Vec<_>')
types('/// The platform\'s own fit allowance:', 'fn unit(px:', '')
swap('typesetter.rs','LayoutUnit, LineBreak, LineTextRange','LayoutUnit, LineTextRange')
swap('typesetter.rs','TextStyle, TextWrap, UnicodeBidi, WhiteSpace, WordBreak, Writing,','TextStyle, Writing,')
swap('typesetter.rs','    shaping::hidden,','')
swap('fonts.rs','use std::collections::HashMap;', '')
for field,shape_type in [('bundled_families','String, Vec<BundledFaceSpec>'),('bundled_face_ids','String, Option<u32>'),('custom_stacks','u16, Vec<StackMember>'),('metrics_cache','FontId, FontMetrics')]:
    swap('fonts.rs',field+': HashMap<'+shape_type+'>',field+': Bank')
    swap('fonts.rs',field+': HashMap::new()',field+': Bank::default()')
swap('fonts.rs','custom_resolved: HashMap<(u16, bool, bool), u32>', 'custom_resolved: Vec<u64>')
swap('fonts.rs','custom_resolved: HashMap::new()', 'custom_resolved: Vec::new()')
swap('fonts.rs','self.custom_resolved.retain(|&(s, _, _), _| s != stack);', '''
        let n=k::ct_invalidate(&mut self.custom_resolved,stack.into()).unwrap();
        self.custom_resolved.truncate(n as usize);''')
fonts('            let key = (stack, italic, bold);','        if plan>>24==1',read('stack.rs'))
swap('fonts.rs','if let Some(i)=self.faces.iter().position(|f|f.name==ps)', 'let i=find_name(&ps,self.faces.iter().map(|f|f.name.as_str())); if i<self.faces.len()')
swap('fonts.rs','let idx = if let Some(i) = self.faces.iter().position(|f| f.name == name)', 'let i=find_name(&name,self.faces.iter().map(|f|f.name.as_str())); let idx = if i<self.faces.len()')
# Keep visual runs borrowed from Core Text until K accepts a slice.
shape('        if text.len() <= MAX_FALLBACK_WINDOW_BYTES', '                let mut gs = Vec::new();', '''
        let retention=k::ct_retention(text.len() as u32,self.fallback_windows.len() as u32).unwrap();
        if retention!=0{
            let mut cached_runs = Vec::new();
            let directions:Vec<_>=glyph_runs.iter().map(|r|u8::from(r.rtl())).collect();
            let mut state=[0;4];
            for ((out_range, out_font),range) in out.iter().zip(reply.chunks_exact(2)){
                if !k::ct_visual(text.as_bytes(),&raw,&directions,range[0],range[1],&mut state).unwrap(){continue;}
                let (os,oe)=(out_range.start,out_range.end);
                let [_,min_r,max_r,rtl]=state.map(|x|x as usize);
                let group_len=max_r-min_r+1;
                let first_rtl=rtl!=0;
''')
swap('shaper.rs','self.fallback_windows.len() >= MAX_FALLBACK_WINDOWS', 'retention==2')
swap(w,'self.fallback_windows.len() >= MAX_FALLBACK_WINDOWS', 'k::ct_retention(0,self.fallback_windows.len() as u32).unwrap()==2')
swap(w,'slice.len() > MAX_FALLBACK_WINDOW_BYTES', 'k::ct_retention(slice.len() as u32,0).unwrap()==0')
shape('/// Maximum number of recent `fallback()` windows', '#[derive(Default)]\nstruct ShapeScratch','')
shape('fn is_safe_ltr_space_edge_neighbor(', 'impl CoreTextShaper {', '')
shape('        if out.iter().any(|(_, f)| *f != requested)', '            let mut lessons=', '''
        if k::ct_train(text.as_bytes(),&reply[..2*count],encode(requested)).unwrap(){
''')
word('        if k::ct_retention(slice.len()', '        let key = WordCacheKey {','')
swap(w,'if !self.word_cache.has_bucket(&key) {','if !k::ct_try_batch(slice.as_bytes(),&key.raw(),&self.word_cache.index).unwrap(){')
word('            if cache_eligible {','                        self.certify_ltr_boundaries(fb_font, word_str','''
            let n=count_clusters(&gs);
            let policy=k::ct_word_policy(word_str.as_bytes(),cache_eligible,rtl,gs.len() as u32,n as u32).unwrap();
            if policy!=0 {
                let cluster_count=n as u16;
                {
                    let safety_bits=if policy==2 {
''')
for limit in ['self.units()', 'self.1']:
    replace('ffi.rs','        let inside = range.location >= 0',';'+'\n',f'''
        let inside=k::ct_cf_range(range.location as i64,range.length as i64,{limit} as i64,false).unwrap()'''.rstrip())
swap('ffi.rs','if !(0..self.1).contains(&start) {','if !k::ct_cf_range(start as i64,0,self.1 as i64,true).unwrap() {',2)
fonts('        let loaded = CtFont::main_bundle_resources_dir()', '        self.bundled_face_ids.insert', '''
        let (mut root,mut data,mut font,mut name)=(None,None,None,None);
        let (mut done,mut ok)=(0,true);
        let loaded=loop {
            let op=k::ct_bundle(done,ok,source.as_bytes(),name.as_ref().is_some_and(|s:&String|!s.is_empty())).unwrap();
            done=op as u32;
            ok=match done {
                0=>break None,
                1=>{root=CtFont::main_bundle_resources_dir();root.is_some()},
                2=>{data=std::fs::read(root.as_ref().unwrap().join(&source[(op>>32) as usize..])).ok();data.is_some()},
                3=>{font=CtFont::from_bytes(data.as_ref().unwrap(),16.);font.is_some()},
                4=>{name=Some(font.as_ref().unwrap().postscript_name());true},
                5|6=>break Some(self.push(if done==5{name.unwrap()}else{source.clone()},font.unwrap()).0),
                _=>unreachable!(),
            }
        };
''')
fonts('        self.sized.clear();','    /// Resolves a generic or custom-stack','''
        let mut done=0;
        loop {
            let op=k::ct_refresh(done,self.faces.len() as u32,self.emphasized_face.unwrap_or(u32::MAX)).unwrap();
            done=op as u32;
            match done {
                0=>break,
                1=>self.sized.clear(),
                2=>self.attrs_cache.clear(),
                3=>self.metrics_cache.clear(),
                4=>self.met.clear(),
                5=>self.generic_faces=[None;16],
                6=>self.custom_resolved.clear(),
                7|8=>{
                    let face=&mut self.faces[(op>>32) as usize];
                    let font=if done==7{CtFont::system(16.)}else{CtFont::system_emphasized(16.)};
                    face.name=font.postscript_name();
                    face.font=font;
                    face.cert=None;
                    face.cmap=None;
                    face.ascii_cmap=None;
                }
                _=>unreachable!()
            }
        }
    }
''')
swap('shaper.rs','collections::{HashMap, VecDeque}','collections::VecDeque')
swap('shaper.rs','extra_opts: HashMap<u8,','extra_opts: Slots<u16,')
swap('shaper.rs','tokenizers: HashMap<Lang,','tokenizers: Slots<Lang,')
shape('        self.single_char_cache.clear();','    /// Attempts to serve an isolated','''
        let mut done=0;
        loop {
            done=k::ct_reset_step(done).unwrap();
            match done {
                0=>break,
                1=>self.single_char_cache.clear(),
                2=>self.word_cache.clear(),
                3=>self.fallback_windows.clear(),
                4=>self.cascade_chars.clear(),
                5=>self.cascade_scripts.clear(),
                6=>self.tokenizers.clear(),
                7=>self.fonts.clear_environment_caches(),
                _=>unreachable!()
            }
        }
    }
    fn options_for(&mut self,level:Option<u8>)->&CfDictionary {
        let slot=k::ct_option_slot(level.map_or(256,u32::from)).unwrap();
        if slot<3{return self.typesetter_opts[slot as usize].get_or_insert_with(||CtTypesetter::options(level));}
        let key=u16::from(level.unwrap());
        if !self.extra_opts.contains_key(&key){self.extra_opts.insert(key,CtTypesetter::options(level));}
        &self.extra_opts[&key]
    }
''')
shape('        let tokenizer = self.tokenizers.entry','        let tokens = tokenizer.words','''
        if !self.tokenizers.contains_key(&lang){
            let locale=self.fonts.lang_tag(lang).and_then(CfLocale::new);
            self.tokenizers.insert(lang,CfTokenizer::new(empty,locale.as_ref()));
        }
        let tokenizer=self.tokenizers.get_mut(&lang)?.as_mut()?;
''')
swap('shaper.rs',"if is_isolated && single_char != Some(' ') {",'''let slice=&req.paragraph[req.target.clone()];
        let route=k::ct_route(flags,slice.as_bytes(),false,false).unwrap();
        if route&1!=0 {''')
swap('shaper.rs','if is_isolated && single_char.is_none() {','if route&2!=0 {')
swap('shaper.rs','if !rtl {\n                if let Some(assembled) = self.try_shape_ltr_words(req)', 'if route&4!=0 {\n                if let Some(assembled) = self.try_shape_ltr_words(req)')
shape('        } else if is_isolated && resolved_font == req.font {','                let sp_gid = self','''
        } else {
            let store=k::ct_route(flags,slice.as_bytes(),resolved_font==req.font,single_clean_run).unwrap();
            if store&16!=0 {
''')
swap('shaper.rs',"} else if !slice.as_bytes().contains(&b' ') {","} else if store&8!=0 {")
types('        // One glyphless interval for each preserved tab','        // Each interval is anchored', '''
        let descriptors:Vec<_>=cells.clone().flat_map(|i|{
            let c=flow.cells[i];
            [c.byte() as u32,(!flow.source(i).is_empty()) as u32|((c.is_tab() as u32)<<1)|((c.is_glyphless_interval() as u32)<<2)]
        }).collect();
        let blank:Vec<_>=glyphless.iter().flat_map(|&(b,x,a)|[b as u64,x.to_bits(),a.to_bits()]).collect();
        let ink:Vec<_>=glyphs.iter().flat_map(|g|[g.glyph.cluster as u64,g.inline.to_f64().to_bits(),f64::from(g.glyph.advance).to_bits()]).collect();
        let mut gaps=vec![0;2+3*cells.len()];
        let n=k::ct_gaps(&descriptors,&blank,&ink,origin,used,retained,trailing,rtl,&mut gaps).unwrap();
        assert_ne!(n,u32::MAX);
        let text_ranges:Vec<_>=gaps[2..n as usize].chunks_exact(3).map(|row|{
            let i=cells.start+row[0] as usize;
            let cell=flow.cells[i];
            let pos=LayoutPoint{x:LayoutUnit::from_raw(row[1] as i32),y:baseline};
            (cell.byte(),interval(cell.ch(),flow.source(i),pos,LayoutUnit::from_raw(row[2] as i32)))
        }).collect();
''')
for i,edge in enumerate(['start','end']):
    swap('typesetter.rs',f'unit(hang_{edge}, Rounding::Trunc)',f'LayoutUnit::from_raw(gaps[{i}] as i32)')
with (src/'ffi.rs').open('a') as f:
    f.write('mod bank {\n'+read('bank.rs')+'\n}\npub(crate) use bank::{Bank, WindowInput, decode as decode_run};\n')
shape('struct CachedFallbackRun {', 'fn is_western_typography_punct(c:char)','')
swap('shaper.rs','    collections::VecDeque,','')
swap('shaper.rs','fallback_windows: VecDeque<FallbackWindow>', 'fallback_windows: Bank')
swap('shaper.rs','single_char_cache: Slots<(FontId, Lang, BidiLevel, FeatureSetId, char), ShapedRun>', 'single_char_cache: Bank')
swap('shaper.rs','cascade_chars: Slots<(FontId, Lang, u32), FontId>', 'cascade_chars: Bank')
swap('shaper.rs','cascade_scripts: Slots<(FontId, Lang, u32), Option<FontId>>', 'cascade_scripts: Bank')
shape('            if let Some(cached) = self.single_char_cache.get', '        let rtl=flags', '''
            if let Some(hit)=self.single_char_cache.scalar(&key,req.target.start as u32){return hit;}
        }
''')
shape('            let mut template = shaped.clone();', '        } else {\n            let store=k::ct_route', '''
            self.single_char_cache.save_scalar((req.font,req.lang,req.level,req.features,ch),&shaped);
''')
swap('shaper.rs','let mut cached_runs = Vec::new();','let mut cached_runs=WindowInput::default();')
shape('                cached_runs.push(CachedFallbackRun {','        // Learn exact', '''
                cached_runs.append(os..oe,*out_font,first_rtl,single_clean,&gs);
            }
            cached_runs.send(&mut self.fallback_windows,text,lang,style.features);
        }
''')
swap(w,'let mut overflow_runs = Vec::new();','let mut overflow_runs=WindowInput::default();')
word('            overflow_runs.push(CachedFallbackRun {','        Some(out)\n', '''
            overflow_runs.append(if is_partial{b_r}else{orig},fb_font,rtl,!rtl,&gs);
        }
        overflow_runs.send(&mut self.fallback_windows,if is_partial{&batch_storage}else{text},lang,features);
''')
swap(w,'self.single_char_cache.get(&sc_key)','self.single_char_cache.scalar(&sc_key,0)')
swap('ffi.rs','Self::new(&text.encode_utf16().collect::<Vec<_>>())','Self::new(&Utf16::new(text).units)')
replace('ffi.rs','        let end = buffer.iter().position', '    }\n}', '''
        let mut output=vec![0;buffer.len()*3];
        let n=k::ct_c_string(&buffer,false,&mut output).unwrap();
        assert_ne!(n,u32::MAX);
        output.truncate(n as usize);
        String::from_utf8(output).unwrap()
''')
replace('ffi.rs','            let len = buf.iter().position', '        }\n    }', '''
            let mut output=vec![0;buf.len()];
            let len=k::ct_c_string(&buf,true,&mut output).unwrap();
            if len==u32::MAX{return None;}
            output.truncate(len as usize);
            Some(std::path::PathBuf::from(String::from_utf8(output).unwrap()))
''')
swap('fonts.rs','self.custom_stacks.insert(stack, members);','''
        let mut kinds=Vec::with_capacity(members.len());
        for (i,m) in members.into_iter().enumerate(){
            kinds.push(match m{
                StackMember::Generic(id)=>id.into(),
                StackMember::Family(name)=>{
                    self.custom_stacks.put_string((stack.into(),i as u32+1),&name);
                    256
                }
            });
        }
        self.custom_stacks.put((u32::from(stack),0),&kinds);
''')
swap('fonts.rs','self.bundled_families.insert(alias, faces);','''
        let id=self.bundled_families.name(&alias,true);
        let mut rows=vec![];
        for (i,f) in faces.iter().enumerate(){
            self.bundled_families.put_string((id,i as u32+1),&f.source);
            rows.extend([u32::from(f.weight),u32::from(f.weight_max),u32::from(f.italic)]);
        }
        self.bundled_families.put((id,0),&rows);
''')
fonts('        let specs = self.bundled_families.get','        let (mut root,mut data', '''
        let id=self.bundled_families.name(alias,false);
        let rows=self.bundled_families.read(&(id,0),None)?;
        let best=k::ct_best(&rows,weight.into(),italic).unwrap();
        let source=self.bundled_families.string((id,best.checked_add(1)?));
        let token=self.bundled_face_ids.name(&source,true) as usize;
        if let Some(cached)=self.bundled_face_ids.read(&token,None){
            return (cached[0]!=0).then(||FontId(cached[1]));
        }
''')
swap('fonts.rs','self.bundled_face_ids.insert(source, loaded);','self.bundled_face_ids.put(token,&[loaded.is_some() as u32,loaded.unwrap_or(0)]);')
fonts('        if let Some(&cached) = self.metrics_cache.get', '        let [ascent,descent,line_gap', '''
        let bits:[u32;7]=if let Some(cached)=self.metrics_cache.read(&id,None){
            cached.try_into().unwrap()
        }else{
            let values=self.font(id).metrics().map(f64::to_bits);
            let mut bits=[0;7];
            assert!(k::ct_metrics(&values,&mut bits).unwrap());
            self.metrics_cache.put(id,&bits);
            bits
        };
''')
swap('fonts.rs','        self.metrics_cache.insert(id, metrics);','')
swap('fonts.rs','generic_faces: [Option<u32>; 16]','generic_faces: Bank')
swap('fonts.rs','generic_faces: [None; 16]','generic_faces: Bank::default()')
swap('fonts.rs','if let Some(idx)=self.generic_faces[slot]{return FontId(idx).at_size(size);}', 'if let Some(v)=self.generic_faces.read(&slot,None){return FontId(v[0]).at_size(size);}')
swap('fonts.rs','self.generic_faces[slot]=Some(id);','self.generic_faces.put(slot,&[id]);')
swap('fonts.rs','self.generic_faces=[None;16]','self.generic_faces.clear()')
swap('fonts.rs','langs: Vec<(String, CfString)>','langs: Vec<CfString>, lang_ids: Bank')
swap('fonts.rs','langs: vec![]','langs: vec![], lang_ids: Bank::default()')
fonts('        let i=find_name(tag,self.langs','    pub(crate) fn lang_tag', '''
        let id=self.lang_ids.name(tag,true);
        if id as usize>self.langs.len(){self.langs.push(CfString::of(tag));}
        Lang(id)
    }
''')
swap('fonts.rs','            .map(|l| &l.1)','')
# The two cluster projections both use ct_monotone. Eliminate the Rust
# visitor and the separate Rust cleanliness calculation for multiple runs.
swap('typesetter.rs','shaper::{attributed, monotone, pens}', 'shaper::{attributed, pens}')
swap('typesetter.rs','monotone(&mut clusters, run.rtl, |cluster| cluster);','k::ct_monotone(&mut clusters,run.rtl).unwrap();')
swap('shaper.rs','monotone(&mut glyphs, rtl, |glyph| &mut glyph.cluster);','normalize_glyphs(&mut glyphs,rtl);')
swap('shaper.rs','monotone(&mut gs, first_rtl, |g| &mut g.cluster);','normalize_glyphs(&mut gs,first_rtl);')
swap(w,'monotone(&mut batch_glyphs, false, |g| &mut g.cluster);','normalize_glyphs(&mut batch_glyphs,false);')
swap(w,'monotone(&mut gs,rtl,|g|&mut g.cluster);','normalize_glyphs(&mut gs,rtl);')
shape('            single_clean_run = !rtl && runs.len() == 1 && {','                // The first run', '''
            let mut start=None;
            let mut clean=false;
            glyphs=Vec::new();
            for run in &runs {
                let (pens,next,ok)=pen_row(run.width,start,rtl,&run.positions,&run.advances);
                start=Some(next);
                clean=ok;
''')
swap('shaper.rs','        }\n\n        normalize_glyphs(&mut glyphs,rtl);','            single_clean_run=runs.len()==1&&clean;\n        }\n\n        normalize_glyphs(&mut glyphs,rtl);')
types('        let lead = runs\n', '        let baseline = unit(baseline', '''
        let ink_positions:Vec<_>=runs.iter().flat_map(|run|run.indices.iter().zip(&run.positions))
            .flat_map(|(i,p)|[utf16.byte(*i) as u64,p.x.to_bits()]).collect();
        let shift=k::ct_shift(origin,retained,rtl,hyphen.is_some(),trim as u64,&ink_positions).unwrap();
''')
