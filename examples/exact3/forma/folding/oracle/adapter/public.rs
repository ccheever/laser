use laser_forma as k;
use check_wire::View;
use folding_wire as packet;

fn loan(mut run:impl FnMut(&mut[u8])->u32)->Vec<u8>{
    let mut dst=vec![0;256];
    loop{
        let n=run(&mut dst);
        if n!=u32::MAX{dst.truncate(n as usize);return dst}
        dst.resize(dst.len().checked_mul(2).unwrap(),0)
    }
}
fn text(run:impl FnMut(&mut[u8])->u32)->String{String::from_utf8(loan(run)).unwrap()}
fn diagnostics(b:&[u8])->Vec<Diagnostic>{
    let mut v=View(b);let mut out=vec![];
    while !v.0.is_empty(){out.push(v.diagnostic())}
    out
}
impl Diagnostic{
    pub(crate) fn new(id:&'static str,message:impl Into<String>,line:u32,col:u32)->Self{
        Diagnostic{id,message:bounded_words(message.into()),line,col}
    }
}
/// Bounded diagnostic text.
pub fn bounded_words(words:String)->String{
    text(|dst|k::forma_bounded_words(words.as_bytes(),dst).unwrap())
}
impl std::fmt::Display for Diagnostic{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.write_str(&text(|dst|k::forma_diagnostic_fmt(self.line,self.col,self.id.as_bytes(),self.message.as_bytes(),dst).unwrap()))
    }
}
impl Vocab{
    /// Schema spelling list.
    pub fn named_lengths<'a>(styles:impl IntoIterator<Item=(&'a str,&'a str)>,lengths:impl IntoIterator<Item=&'a str>)->Vec<String>{
        let s=packet::names(&styles.into_iter().collect::<Vec<_>>(),&lengths.into_iter().collect::<Vec<_>>());
        let b=loan(|dst|k::forma_vocab_named_lengths(&s,dst).unwrap());
        let mut v=View(&b);let mut out=vec![];
        while !v.0.is_empty(){out.push(v.text())}
        out
    }
}
/// Checker size and depth.
pub fn within_bounds(s:&str)->bool{k::forma_within_bounds(s.as_bytes()).unwrap()}
/// Refusal for an oversized name.
pub fn over_name(name:&str)->Option<(&'static str,String)>{
    let b=loan(|dst|k::forma_over_name(name.as_bytes(),dst).unwrap());
    let mut r=View(&b);
    match r.word(){0=>None,2=>Some(("forma-value-size",std::str::from_utf8(r.0).unwrap().into())),_=>unreachable!()}
}
/// WCAG ratio.
pub fn ratio(fg:&str,bg:&str)->Option<f64>{
    match k::forma_ratio(fg.as_bytes(),bg.as_bytes()).unwrap(){0=>None,bits=>Some(f64::from_bits(bits))}
}
/// White contrast and scheme.
pub fn white_over(tokens:&[Checked],role:&str)->Option<(f64,bool)>{
    match k::forma_white_over(&packet::white(tokens),role.as_bytes()).unwrap(){
        0=>None,v=>Some((f64::from_bits(v&0x7fff_ffff_ffff_ffff),v>>63!=0))
    }
}
/// Export name and role aliases.
pub fn exports_names(line:&str,name:&str,role:Option<&str>)->bool{
    k::forma_exports_names(line.as_bytes(),name.as_bytes(),role.unwrap_or_default().as_bytes(),role.is_some()).unwrap()
}
/// Light/dark fallbacks.
pub fn fallback(value:&Folded,vocab:&Vocab)->Option<[String;2]>{
    let s=packet::design(&Design::default(),vocab);
    let f=fold::pack_check(value);
    let b=loan(|dst|k::forma_fallback(&s,&f,dst).unwrap());
    let mut r=View(&b);
    (!b.is_empty()).then(||[r.text(),r.text()])
}
impl Folding{
    /// Generate IR.
    pub fn ir(&self)->String{ir::write(self)}
    /// Borrow the selected value.
    pub fn value(&self,name:&str,tuple:usize)->Option<&Value>{
        match k::forma_folding_value(&packet::lookup(&self.tokens),name.as_bytes(),tuple as u64).unwrap(){
            u32::MAX=>None,i=>Some(&self.tokens[i as usize].values[tuple])
        }
    }
    /// Declared axis combination.
    pub fn tuple(&self,modes:&[(&str,&str)])->Option<usize>{
        match k::forma_folding_tuple(&packet::modes(&self.design,modes)).unwrap(){
            0=>None,v=>Some((v-1) as usize)
        }
    }
}
