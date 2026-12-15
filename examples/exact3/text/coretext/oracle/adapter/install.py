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
