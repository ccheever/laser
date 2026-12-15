import os,shutil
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
(root/'build.rs').write_text('''fn main() {
    if std::env::var("CARGO_CFG_TARGET_VENDOR").as_deref()!=Ok("apple"){return;}
    let dir=std::env::var("CT_ABI").unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=ct");
    println!("cargo:rerun-if-changed={dir}/libct.a");
}''')
def shape(a,b,body): replace('shaper.rs',a,b,body)
shape('pub(super) fn coalesce_script_core','#[derive(Default)]\npub struct CoreTextShaper','''
pub(super) fn coalesce_script_core(c:char)->Option<CoalesceScript>{
    use CoalesceScript::*;
    match k::ct_script(c as u32).unwrap(){1=>Some(Hebrew),2=>Some(Arabic),3=>Some(Devanagari),4=>Some(Hangul),_=>None}
}
fn is_western_typography_punct(c:char)->bool{k::ct_char(c as u32).unwrap()&1!=0}
''')
shape('fn snap_x_offset','impl CoreTextShaper {','''
fn snap_x_offset(x:f64)->f32{k::ct_snap(x).unwrap()}
fn is_coalescable_script_char(c:char)->bool{k::ct_char(c as u32).unwrap()&2!=0}
fn is_safe_ltr_space_edge_neighbor(c:char)->bool{k::ct_char(c as u32).unwrap()&4!=0}
fn is_cjk_punct_outside(c:char)->bool{k::ct_char(c as u32).unwrap()&8!=0}
fn is_cjk_compressible_edge(c:char)->bool{k::ct_char(c as u32).unwrap()&16!=0}
fn is_safe_fallback_neighbor(c:char,rtl:bool)->bool{k::ct_char(c as u32).unwrap() & (if rtl{64}else{32})!=0}
''')
shape('        if req.target.is_empty()', '        if let Some(ch) = single_char', '''
        let Ok([a,b,c,d])= <[u32;4]>::try_from([req.target.start,req.target.end,req.context.start,req.context.end].map(u32::try_from).into_iter().collect::<Result<Vec<_>,_>>().unwrap_or_default()) else {return empty(req.font);};
        let flags=k::ct_shape(req.paragraph.as_bytes(),a,b,c,d,req.font.size().to_bits(),req.level.0.into()).unwrap();
        if flags==0{return empty(req.font);}
        let is_isolated=flags&2!=0;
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
shape('        boundaries.sort_unstable();','        Some(Segmentation {','''
        let mut raw:Vec<_>=boundaries.into_iter().map(|x|x as u32).collect();
        let n=k::ct_boundaries(&mut raw).unwrap() as usize;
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
word('        let mut glyphs = Vec::with_capacity(cached.glyphs.len());', '        let safety_bits = single_word_safety', '''
        let glyphs=rebased(&cached.glyphs,target_start,false);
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
assert len(symbols)==len(re.findall(r'^pub fn ct_',bindings,re.M))<=128
(abi/'observed.rs').write_text(bindings+'\n'+read('trace.rs'))
swap('ffi.rs','"/ct.rs"','"/observed.rs"')
