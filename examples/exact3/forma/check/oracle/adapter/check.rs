use crate::check_wire::{design as packet,View};
use laser_forma as k;

fn put(b:&mut Vec<u8>,v:u32){b.extend(v.to_le_bytes())}
fn text(b:&mut Vec<u8>,s:&str){put(b,s.len() as u32);b.extend(s.as_bytes())}
fn at(s:&[u8],p:u32)->u32{View(&s[p as usize..]).word()}
fn field(s:&[u8],p:u32)->&str{View(&s[at(s,p) as usize..]).borrow()}
fn kind(n:u32)->Kind{
    use Kind::*;
    [Color,Length,Number,BoxShadow,TextShadow,Duration,Easing,Type,Family][n as usize]
}
fn buffer(mut call:impl FnMut(&mut[u8])->u32)->Vec<u8>{
    let mut b=vec![0;128];
    loop{
        let n=call(&mut b);
        if n!=u32::MAX{b.truncate(n as usize);return b}
        b.resize(b.len()*2,0)
    }
}
fn report(err:&mut Vec<u8>,mut call:impl FnMut(&mut[u8])->u64)->u32{
    let p=err.len();
    let mut n=256;
    loop{
        err.resize(p+n,0);
        let r=call(&mut err[p..]);
        if r as u32!=u32::MAX{err.truncate(p+r as u32 as usize);return (r>>32) as u32}
        n*=2;
    }
}
fn grow(g:&mut Vec<u32>){g.resize(g.len()*2,0)}
fn items(s:&str)->Result<Vec<css::Item>,FoldError>{
    css::parse(s).map_err(|message|FoldError{id:css::refusal_id(s,&message),message})
}

struct Literal<'a>(&'a [u8]);
impl Names for Literal<'_>{
    fn named(&mut self,key:&str)->Result<Named,FoldError>{
        let b=buffer(|b|k::forma_literal(self.0,key.as_bytes(),b).unwrap());
        let mut v=View(&b);
        match v.word(){
            0=>Ok(Named::Unknown),
            1=>Ok(Named::Role(key_text(v.0))),
            2=>Err(FoldError{id:"forma-dial",message:key_text(v.0)}),
            _=>unreachable!(),
        }
    }
}
fn key_text(bytes:&[u8])->String{std::str::from_utf8(bytes).unwrap().to_owned()}

fn read_dial(tag:u32,v:f64,color:Option<Folded>)->Option<DialValue>{
    Some(match tag{
        0=>return None,
        1=>DialValue::Color(color.unwrap()),
        2=>DialValue::Length(v),
        3=>DialValue::Number(v),
        4..=6=>DialValue::Inherited([DialKind::Color,DialKind::Length,DialKind::Number][(tag-4) as usize]),
        _=>unreachable!(),
    })
}
fn literal(s:&[u8],d:&crate::Dial,i:u32)->(Vec<u8>,Option<Folded>){
    let mut x=vec![];let mut color=None;
    if k::forma_dial_request(s,i).unwrap(){
        match items(&d.value.value).and_then(|it|fold::color(&it,&mut Literal(s))){
            Err(e)=>{put(&mut x,2);text(&mut x,e.id);text(&mut x,&e.message)}
            Ok(f@Folded::Host(_))=>{put(&mut x,1);x.extend(f.css().as_bytes())}
            Ok(f)=>{put(&mut x,0);color=Some(f)}
        }
    }
    (x,color)
}

struct Loans<'a>{
    s:&'a [u8],tab:&'a [u32],digits:&'a [u32],vocab:&'a Vocab,
    g:Vec<u32>,values:Vec<Option<Value>>,dials:Vec<Option<DialValue>>,
    err:Vec<u8>,
}
struct Scope<'a,'b>{host:&'a mut Loans<'b>,tuple:u32}
fn inheritance(v:Option<&Value>)->u32{
    match v{Some(Value::Inherited(k))=>*k as u32,Some(_)=>9,None=>10}
}
fn from_dial(d:&DialValue)->Value{
    match d{
        DialValue::Inherited(v)=>Value::Inherited(kind(*v as u32)),
        DialValue::Color(f)=>Value::Color(f.clone()),
        DialValue::Length(n)=>Value::Length(Length::Px(*n)),
        DialValue::Number(n)=>Value::Number(*n),
    }
}
impl Scope<'_, '_>{
    fn request(&mut self,key:&str,mode:u32,kind:u32)->Vec<u8>{
        let h=&mut self.host;
        buffer(|b|{
            let n=k::forma_scope(h.s,key.as_bytes(),h.tab,mode,kind,&mut h.g,b).unwrap();
            if n==u32::MAX{grow(&mut h.g)}
            n
        })
    }
    fn resolved(&mut self,tag:u32,i:u32)->Option<Value>{
        match tag{
            1=>{let h=self.host.value(i,self.tuple);self.host.values[h as usize].clone()}
            2=>Some(from_dial(self.host.dials[i as usize].as_ref().unwrap())),
            _=>unreachable!()
        }
    }
    fn declared(&mut self,key:&str)->Option<Option<Value>>{
        let b=self.request(key,2,0);
        let mut r=View(&b);
        let op=r.word();
        (op!=0).then(||self.resolved(op,r.word()))
    }
}
impl Names for Scope<'_, '_>{
    fn base(&mut self,key:&str)->bool{at(&self.request(key,1,0),0)==3}
    fn named(&mut self,key:&str)->Result<Named,FoldError>{
        let b=self.request(key,0,0);
        let mut r=View(&b);
        let op=r.word();
        match op{
            0=>Ok(Named::Unknown),4=>Ok(Named::Role(r.text())),
            5=>Err(FoldError{id:r.id(),message:r.text()}),
            1|2=>{
                let val=self.resolved(op,r.word());
                let result=self.request(key,5,inheritance(val.as_ref()));
                let mut check=View(&result);
                if check.word()==5{return Err(FoldError{id:check.id(),message:check.text()})}
                Ok(match val.unwrap(){
                    Value::Number(n)=>Named::Number(n),Value::Color(c)=>Named::Color(c),
                    Value::Length(l)=>Named::Length(l),Value::Shadow(s)=>Named::Shadow(s),
                    Value::Duration(n)=>Named::Duration(n),Value::Easing(s)=>Named::Easing(s),
                    Value::Type(t)=>Named::Type(t),Value::Family(s)=>Named::Family(s),
                    Value::Inherited(_)=>unreachable!()
                })
            }
            _=>unreachable!()
        }
    }
}
impl Loans<'_>{
    fn fold(&mut self,tuple:u32,f:u32,action:u32)->Option<Value>{
        let s=self.s;let tab=self.tab;
        let src=field(s,f);
        let named=|key:&str|{
            let mut b=[0;4];
            k::forma_scope(s,key.as_bytes(),tab,4,0,&mut [],&mut b).unwrap();
            at(&b,0)==3
        };
        let mut scope=Scope{host:self,tuple};
        let result=match action{
            0=>items(src).and_then(|it|fold::color(&it,&mut scope)).map(Value::Color),
            1=>items(src).and_then(|it|measure::length(&it,&mut scope,&named)).map(Value::Length),
            2=>items(src).and_then(|it|measure::number(&it,&mut scope)).map(Value::Number),
            3|4=>crate::shadow::fold(src,action==4,&mut scope).map(Value::Shadow),
            5=>items(src).and_then(|it|crate::motion::duration(&it,&mut scope)).map(Value::Duration),
            6=>items(src).and_then(|it|crate::motion::easing(&it,&mut scope)).map(Value::Easing),
            7=>crate::typeface::fold(src,&mut scope,&named).map(Value::Type),
            8=>crate::typeface::family(src,&mut scope).map(Value::Family),
            _=>unreachable!(),
        };
        match result{
            Ok(v)=>Some(v),
            Err(e)=>{
                report(&mut self.err,|b|k::forma_operand_error(s,e.id.as_bytes(),e.message.as_bytes(),f,b).unwrap() as u64);
                None
            }
        }
    }
    fn operand(&mut self,req:[u32;5])->Option<Value>{
        let [action,kind,tuple,f,base]=req;
        let s=self.s;
        if action==4{
            let msg=buffer(|b|k::forma_split_check(s,base,f,b).unwrap());
            if !msg.is_empty(){self.err.extend(msg);return None}
            let a=self.fold(tuple,base,0)?;
            let b=self.fold(tuple,f,0)?;
            let light=fold::pack_check(a.color().unwrap());let dark=fold::pack_check(b.color().unwrap());
            let mut bytes=vec![];
            let tag=report(&mut bytes,|dst|k::forma_split_join(s,&light,&dark,f,dst).unwrap());
            if tag==0{self.err.extend(bytes);return None}
            return Some(Value::Color(fold::unpack_check(&bytes)))
        }
        let b=buffer(|dst|k::forma_ask_operand(s,self.tab,f,kind,dst).unwrap());
        let op=at(&b,0);
        if op!=9{return self.fold(tuple,f,op)}
        let key=key_text(&b[12..]);
        let val=Scope{host:self,tuple}.declared(&key);
        let actual=val.as_ref().map_or(9,|item|inheritance(item.as_ref()));
        match report(&mut self.err,|b|k::forma_inherit(s,key.as_bytes(),f,kind,actual,b).unwrap()){
            9=>val.unwrap(),10=>None,next=>self.fold(tuple,f,next)
        }
    }
    fn begin(&mut self,i:u32,arg:u32,mode:u32)->[u32;5]{
        let mut req=[0;5];
        report(&mut self.err,|dst|{
            let n=k::forma_begin(self.s,self.tab,self.digits,i,arg,mode,&mut self.g,&mut req,dst).unwrap();
            if n==u32::MAX{grow(&mut self.g)}
            n as u64
        });
        req
    }
    fn unwind(&mut self,level:u32,h:u32){
        let mut names=vec![];
        match &self.values[h as usize]{
            Some(Value::Length(Length::Named(n)))=>text(&mut names,n),
            Some(Value::Length(Length::Base(r)))=>for n in r.bases(){text(&mut names,n)},
            Some(Value::Shadow(sh))=>for n in sh.bases(){text(&mut names,n)},
            Some(Value::Type(t))=>if let Length::Named(n)=&t.size{text(&mut names,n)},
            _=>{}
        }
        while k::forma_unwind(self.s,&names,level,h,&mut self.g).unwrap()==u32::MAX{grow(&mut self.g)}
    }
    fn slot(&mut self,v:Option<Value>)->u32{
        if v.is_none(){return 1}
        self.values.push(v);
        self.values.len() as u32-1
    }
    fn value(&mut self,mut i:u32,tuple:u32)->u32{
        let level=self.g[4];
        let mut guards=vec![];
        let h=loop{
            let mut req=[0;5];
            report(&mut self.err,|dst|k::forma_lookup(self.s,&self.g,i,tuple,&mut req,dst).unwrap() as u64);
            if req[0]==0{break req[1]}
            let guard=crate::bound::deeper();
            req=self.begin(i,tuple,guard.is_some() as u32);
            guards.push(guard);
            match req[0]{
                0=>break req[1],
                2=>i=req[1],
                3|4=>{let val=self.operand(req);break self.slot(val)}
                _=>unreachable!(),
            }
        };
        self.unwind(level,h);
        h
    }
    fn hidden(&mut self,i:u32,which:u32){
        let level=self.g[4];
        let req=self.begin(i,which,2);
        if req[0]==5{return}
        let val=self.operand(req);
        let h=self.slot(val);
        self.unwind(level,h)
    }
    fn metadata(&mut self,i:u32,values:Vec<Value>)->Checked{
        let s=self.s;let tab=self.tab;
        let names=buffer(|dst|k::forma_token_name(s,tab,i,dst).unwrap());
        let mut r=View(&names);let name=r.text();let role=(!r.0.is_empty()).then(||r.text());
        let mut data=vec![];
        for val in &values{
            put(&mut data,val.kind() as u32);
            let bytes=val.color().map(fold::pack_check).unwrap_or_default();
            put(&mut data,bytes.len() as u32);data.extend(bytes)
        }
        let fixed=report(&mut self.err,|b|k::forma_scheme(s,&data,i,b).unwrap())!=0;
        let mut seen=vec![0;64];
        let mut list=vec![0;128];
        let n=report(&mut self.err,|b|{
            let v=k::forma_pairs(s,tab,i,&mut seen,&mut list,b).unwrap();
            if v as u32==u32::MAX{grow(&mut seen);list.resize(list.len()*2,0)}
            v
        });
        let mut r=View(&list[..n as usize]);
        let mut pairs=vec![];
        while !r.0.is_empty(){pairs.push(r.text())}
        Checked{name,role,kind:kind(tab[(tab[2]+12*i) as usize]),values,pairs,fixed,
            names:vec![],bases:vec![],reads:vec![],dials:vec![],by_tuple:Default::default()}
    }
    fn read_graph(&self,i:u32,token:&mut Checked,design:&Design){
        let b=buffer(|dst|k::forma_graph_view(&self.g,i,dst).unwrap());
        let mut r=View(&b);
        for _ in 0..r.word(){
            let j=r.word();
            let name=buffer(|dst|k::forma_token_name(self.s,self.tab,j,dst).unwrap());
            token.names.push(View(&name).text())
        }
        for _ in 0..r.word(){token.reads.push(design.dials[r.word() as usize].name.value.clone())}
        for _ in 0..r.word(){token.bases.push(self.vocab.bases[r.word() as usize].clone())}
        for _ in 0..r.word(){token.dials.push(design.dials[r.word() as usize].name.value.clone())}
        let t=&mut token.by_tuple;
        let count=r.word();
        for _ in 0..count{
            t.selected.push(std::array::from_fn(|_|r.word().checked_sub(1).map(|x|x as usize)));
        }
        if count!=0{
            for _ in 0..r.word(){
                let refs=(0..r.word()).map(|_|r.word()).collect();
                let bases=(0..r.word()).map(|_|self.vocab.bases[r.word() as usize].clone()).collect();
                t.reads.push((refs,bases))
            }
            t.at=r.0.to_vec()
        }
    }
}
