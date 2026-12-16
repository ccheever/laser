use crate::at_bridge as k;
use crate::selection::at_views;
mod loans {include!(concat!(env!("AT_WORK"),"/loans.rs"));}
use loans::{plan_rows, Providers, size, NONE};

struct Domains {
    tables: at_views::bytecode::Tables,
    sites: Vec<u32>,
    views: at_views::Views,
    scratch: Vec<u32>,
    values: Vec<u64>,
}

fn grow<T: Default+Clone>(v:&mut Vec<T>){
    let next=v.len().saturating_mul(2).min(u32::MAX as usize);
    assert!(next>v.len(),"K slice extent");
    v.resize(next,T::default());
}

impl Domains {
    fn new(p:&Plan)->Self {
        let tables=at_views::bytecode::Tables::new(p);
        let n=tables.p.len();
        Self {tables,sites:at_views::sites(p),views:at_views::project(p),
              scratch:vec![0;n],values:vec![0;n]}
    }
    fn ancestors(&mut self,_:&Plan,n:&exact_plan::NodesRow)->Vec<u32>{
        loop {
            match k::at_admission_ancestors(&self.sites,n.parent.map_or(NONE,|v|v.0),
                n.arm.map_or(NONE,|v|v.0),&mut self.scratch).unwrap(){
                0=>return self.scratch[1..1+self.scratch[0] as usize].to_vec(),
                2=>grow(&mut self.scratch),
                code=>panic!("K ancestor status {code}"),
            }
        }
    }
    fn code<'a>(&self,p:&'a Plan,b:&exact_plan::BindingsRow)->&'a [u8]{
        let raw=p.code(b.expr);
        match k::plan_read_code(&self.views.derives,&p.code,raw).unwrap(){
            NONE=>raw,
            i=>p.code(p.derives[i as usize].body),
        }
    }
    fn words(&mut self,p:&Plan,i:usize,_:&exact_plan::BindingsRow)->(bool,Vec<String>){
        loop {
            let status=k::at_admission_words(&self.tables.p,&self.tables.text,&p.code,size(i),
                &mut self.scratch,&mut self.values).unwrap();
            if status==2 {grow(&mut self.values); continue}
            let words=self.values[1..1+self.values[0] as usize].iter()
                .map(|&id|p.str(exact_plan::StrId(id.try_into().unwrap())).to_owned()).collect();
            return (status==1,words)
        }
    }
}

fn take(data:&mut &[u8])->u32{
    let (word,tail)=data.split_at(4);
    *data=tail;
    u32::from_le_bytes(word.try_into().unwrap())
}
fn text(data:&mut &[u8])->Option<String>{
    let n=take(data);
    if n==NONE{return None}
    let (bytes,tail)=data.split_at(n as usize);
    *data=tail;
    Some(String::from_utf8(bytes.to_vec()).unwrap())
}
impl IosAdmissionRefusal {
    pub fn sites(&self)->BTreeSet<exact_core_plan::AdmissionSite>{
        use exact_core_plan::AdmissionSite::{Node,NodeBinding};
        let ids:Vec<_>=self.nodes.iter().map(|id|id.0).collect();
        let mut pairs=vec![0;2*ids.len()];
        let n=k::at_ios_admission_refusal_sites(&ids,self.binding.map_or(NONE,|v|v.0),&mut pairs).unwrap();
        pairs[..2*usize::try_from(n).unwrap()].chunks_exact(2).map(|pair|{
            let id=NodesId(pair[0]);
            match pair[1]{NONE=>Node(id),v=>NodeBinding(id,exact_plan::BindingsId(v))}
        }).collect()
    }
}

pub fn format_refusal_guidance(raw:&str)->(Option<String>,Option<String>){
    let mut dst=vec![0;256];
    let mut n=k::at_format_refusal_guidance(raw.as_bytes(),&mut dst).unwrap();
    if n<0 {
        dst.resize((-n).try_into().unwrap(),0);
        n=k::at_format_refusal_guidance(raw.as_bytes(),&mut dst).unwrap();
    }
    if n==0{return (None,None)}
    let mut parts=dst[..n as usize].split(|&c|c==0).map(|s|String::from_utf8(s.to_vec()).unwrap());
    (parts.next(),parts.next())
}

pub(crate) fn ios_links(p:&Plan,images:bool,tier:bool,hints:bool,scene:bool)->Result<String,String>{
    let f=k::at_ios_links(images,tier,hints,scene).unwrap();
    exact_core_link::emit_uikit(p,f&1!=0,f&2!=0,f&4!=0,f&8!=0)
}

fn drive(p:&Plan,app:&Path,mut call:impl FnMut(&[u8],&mut [u8])->Result<i64,k::LaserError>)->Vec<u8>{
    let mut provider=Providers::new(p,app);
    let mut dst=vec![0;512];
    loop {
        match call(&provider.log,&mut dst).unwrap(){
            n if n>=0=>{dst.truncate(n as usize);return dst}
            -1=>grow(&mut dst),
            n if n<=-256=>{
                let request=u32::try_from(-n).unwrap();
                provider.complete(request/256,request%256);
            }
            n=>panic!("K admission status {n}")
        }
    }
}

pub(crate) fn product_refusals(p:&Plan,canvas:bool,world:bool)->Vec<String>{
    let data=drive(p,Path::new(""),|log,dst|k::at_product_refusals(log,canvas,world,dst));
    let mut s=data.as_slice();
    let mut messages=vec![];
    while !s.is_empty(){messages.push(text(&mut s).unwrap())}
    messages
}
pub(crate) fn bar_menu_nodes(plan:&Plan)->BTreeSet<NodesId>{
    let p=plan_rows(plan);
    let n=plan.nodes.len();
    let (mut f,mut ends,mut shape)=(vec![0;n],vec![0;n],vec![0;3*n+10]);
    let data=drive(plan,Path::new(""),|_,dst|k::at_bar_menu_nodes(&p,&mut f,&mut ends,&mut shape,dst));
    data.chunks_exact(4).map(|b|NodesId(u32::from_le_bytes(b.try_into().unwrap()))).collect()
}

type Verdict=Result<(),Vec<IosAdmissionRefusal>>;
fn verdict(data:Vec<u8>)->Verdict {
    if data.is_empty(){return Ok(())}
    let mut s=data.as_slice();
    let mut rows=vec![];
    while !s.is_empty(){
        let key=text(&mut s);
        let message=text(&mut s).unwrap();
        let guidance=text(&mut s);
        let binding=match take(&mut s){NONE=>None,v=>Some(exact_plan::BindingsId(v))};
        let nodes=(0..take(&mut s)).map(|_|NodesId(take(&mut s))).collect();
        rows.push(IosAdmissionRefusal{key,message,guidance,binding,nodes});
    }
    Err(rows)
}

pub fn admit_ios_plan(plan:&Plan,app_dir:&Path,is_origin:bool)->Verdict{
    let p=plan_rows(plan);
    let n=plan.nodes.len();
    let (mut f,mut ends,mut shape)=(vec![0;n],vec![0;n],vec![0;3*n+10]);
    verdict(drive(plan,app_dir,|log,dst|k::at_admit_ios_plan(&p,log,is_origin,&mut f,&mut ends,&mut shape,dst)))
}
pub fn check_ios_plan(plan:&Plan,app_dir:&Path,is_origin:bool,check_links:bool)->Verdict{
    let p=plan_rows(plan);
    let n=plan.nodes.len();
    let (mut f,mut ends,mut shape)=(vec![0;n],vec![0;n],vec![0;3*n+10]);
    verdict(drive(plan,app_dir,|log,dst|k::at_check_ios_plan(&p,log,is_origin,check_links,&mut f,&mut ends,&mut shape,dst)))
}
