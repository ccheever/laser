use laser_forma as k;

impl Param {
    /// The name below the final component identity separator.
    pub fn short(&self)->&str {
        &self.full[k::forma_param_short(self.full.as_bytes()).unwrap() as usize..]
    }
}
impl Params {
    /// Whether the application contributes any rows.
    pub fn is_empty(&self)->bool{
        k::forma_params_empty(self.list.len() as u32,self.joined.len() as u32,self.joined_icons.len() as u32).unwrap()
    }
}
#[derive(Debug,Clone)]
/// An owned lookup index for one list of parameters.
pub struct Index {
    data:Vec<u8>,
    table:Vec<u32>,
}
impl Default for Index {
    fn default()->Self{Self::new(&NONE)}
}
impl Index {
    fn build(data:Vec<u8>,n:usize)->Self{
        let mut table=vec![0;24*n+12];
        loop {
            let used=k::forma_params_index(&data,&mut table).unwrap();
            if used!=u32::MAX {table.truncate(used as usize);return Self{data,table}}
            table.resize(table.len()*2,0)
        }
    }
    /// Build the index, retaining full and short names.
    pub fn new(p:&Params)->Self{ Self::build(param_packet(p,None),p.list.len()+p.components.len()) }
    /// Resolve a name using this index.
    pub fn named<'a>(&self,p:&'a Params,name:&str)->Result<&'a Param,Unnamed>{
        match k::forma_param_lookup(&self.data,&self.table,name.as_bytes()).unwrap(){
            u32::MAX=>Err(Unnamed::Unknown),
            0xffff_fffe=>Err(Unnamed::Ambiguous),
            i=>Ok(&p.list[i as usize])
        }
    }
}
/// Resolve one full or unambiguous short name.
pub fn named<'a>(p:&'a Params,name:&str)->Result<&'a Param,Unnamed>{Index::new(p).named(p,name)}
/// Unique sorted component identities bearing this name.
pub fn called<'a>(p:&'a Params,name:&str)->Vec<&'a str>{
    let index=Index::new(p);
    let mut order=vec![0;p.list.len()+p.components.len()+1];
    let mut dst=vec![0;8*order.len()];
    let used=k::forma_params_called(&index.data,&index.table,name.as_bytes(),&mut order,&mut dst).unwrap();
    let mut r=ParamReader(&dst[..used as usize]);let mut list=Vec::new();
    while !r.0.is_empty(){
        let slot=r.word() as usize;
        let id=if slot<p.list.len(){&p.list[slot].full}else{&p.components[slot-p.list.len()]};
        list.push(&id[..r.word() as usize])
    }
    list
}

struct ParamReader<'a>(&'a [u8]);
impl ParamReader<'_>{
    fn word(&mut self)->u32{
        let (a,b)=self.0.split_at(4);self.0=b;u32::from_le_bytes(a.try_into().unwrap())
    }
    fn text(&mut self)->String{
        let len=self.word() as usize;
        let (a,b)=self.0.split_at(len);self.0=b;String::from_utf8(a.to_vec()).unwrap()
    }
}
fn additions(mut d:Design,p:&Params,authored:bool)->Design{
    let index=Index::build(param_packet(p,Some(&d)),p.list.len()+p.components.len());
    let mut table=vec![0;12+6*(d.params.len()+d.tokens.len()+d.icons.len())];
    let mut tmp=vec![0;index.data.len()];
    let mut dst=vec![0;index.data.len()];
    let n=loop {
        let n=k::forma_params_laid(authored,&index.data,&index.table,&mut table,&mut tmp,&mut dst).unwrap();
        if n!=u32::MAX {break n as usize}
        table.resize(table.len()*2,0);tmp.resize(tmp.len()*2,0);dst.resize(dst.len()*2,0)
    };
    let mut r=ParamReader(&dst[..n]);
    while !r.0.is_empty(){
        let tag=r.word();
        match tag{
            0=>d.tokens.push(p.joined[r.word() as usize].clone()),
            1=>d.icons.push(p.joined_icons[r.word() as usize].clone()),
            2|3=>{
                let (line,col,vl,vc,source)=(r.word(),r.word(),r.word(),r.word(),r.word());
                let name=At{value:r.text(),line,col};let kind=r.text();
                let value=At{value:r.text(),line:vl,col:vc};
                let whens=if source==0{vec![]}else{d.params[source as usize-1].whens.clone()};
                let t=Token{name,value,kind:(tag==2).then_some(kind),meta:Vec::new(),whens};
                if tag==2{d.tokens.push(t)}else{d.icons.push(t)}
            }
            _=>unreachable!(),
        }
    }
    d
}
pub(crate) fn defaults(d:Design)->Design{additions(d,&NONE,true)}
/// Return the design with package rows and parameter replacements.
pub fn laid(d:&Design,p:&Params)->Design{
    let mut out=additions(d.clone(),p,false);
    crate::icon::aliased(&mut out.icons);
    out
}
