use super::{Mapped,Unmapped,kinds};
use crate::{k,xwire,View,Design,Diagnostic,Vocab,Token,At};
use crate::syntax::{Axis,When};
use crate::budget::import_loan;

fn exhausted()->Diagnostic{
    Diagnostic::new("forma-import-source",crate::budget::spent().unwrap(),1,1)
}

struct Inputs<'a>{
    design:&'a Design,
    tokens:&'a [Mapped],
    axes:&'a [(String,Vec<String>)],
    vocab:&'a Vocab,
    s:Vec<u8>,
}
impl Inputs<'_>{
    fn observed_kinds(&self)->Vec<u8>{
        let d=self.design;
        let mut mask=vec![0;1+d.tokens.len()+d.dials.len()];
        loop{
            let mut probe=d.clone();
            let mut omit=mask[1..].iter();
            probe.tokens.retain(|_|*omit.next().unwrap()==0);
            probe.dials.retain(|_|*omit.next().unwrap()==0);
            let q=xwire::reply(&crate::check_design(probe,self.vocab));
            match k::forma_import_thin(&self.s,&q,&mut mask).unwrap(){
                0=>return q,1=>continue,_=>unreachable!()
            }
        }
    }
    fn branch(&self,i:usize,j:usize,line:u32)->When{
        let (conds,value)=&self.tokens[i].whens[j];
        When{conds:conds.clone(),value:At{value:value.clone(),line,col:1},line,col:1}
    }
    fn fold(&self,mode:u32,tab:&[u32],buf:&mut Vec<u32>)->Result<crate::Folding,Vec<Diagnostic>>{
        let data=crate::loan(|dst|{
            let n=k::forma_import_lay(&self.s,tab,mode,buf,dst).unwrap();
            if n==u32::MAX{buf.resize(2*buf.len(),0)}
            n
        });
        let mut v=View(&data);let mut d=self.design.clone();
        while !v.0.is_empty(){
            let tag=v.word();let i=v.word() as usize;let x=v.word();let y=v.word() as usize;
            match tag{
                1=>d.axes.push(Axis{name:At{value:self.axes[i].0.clone(),line:x,col:y as u32},values:self.axes[i].1.clone(),under_dark:false}),
                2=>d.axes[i].values.push(self.axes[x as usize].1[y].clone()),
                3=>{
                    let t=&self.tokens[i];
                    let at=|value:String|At{value,line:x,col:y as u32};
                    d.tokens.push(Token{name:at(t.name.clone()),value:at(t.value.clone()),kind:t.kind.map(String::from),meta:vec![],
                        whens:(0..t.whens.len()).map(|j|self.branch(i,j,x)).collect()});
                }
                4=>{
                    d.tokens[y].name.line=x;
                    d.tokens[y].value=At{value:self.tokens[i].value.clone(),line:x,col:1};
                    d.tokens[y].whens=(0..v.word()).map(|_|{
                        let source=v.word();let j=v.word() as usize;
                        if source==0{self.design.tokens[y].whens[j].clone()}
                        else{self.branch(source as usize-1,j,x-i as u32+source-1)}
                    }).collect()
                }
                _=>unreachable!()
            }
        }
        crate::check_design(d,self.vocab)
    }
    fn notes(&self,q:&[u8],tab:&mut [u32],pool:&mut Vec<u8>){
        while k::forma_import_notes(&self.s,q,tab,pool).unwrap()==u32::MAX{pool.resize(2*pool.len(),0)}
    }
}

pub(super) fn landing(tokens:&[Mapped],axes:&[(String,Vec<String>)],owned:&[&str],design:&Design,vocab:&Vocab)->Result<Vec<Option<String>>,Diagnostic>{
    let s=kinds::validated(xwire::packet(design,vocab,tokens,axes,owned,&[]),false,tokens.len());
    let input=Inputs{design,tokens,axes,vocab,s};
    let s=&input.s;
    let q=input.observed_kinds();
    let mut tab=vec![0;128+32*(design.tokens.len()+tokens.len())];
    let mut pool=vec![0;256];
    let mut buf=vec![0;256+design.tokens.len()+tokens.len()];
    while k::forma_import_initial(s,&q,&mut tab).unwrap()==u32::MAX{tab.resize(2*tab.len(),0)}
    input.notes(&q,&mut tab,&mut pool);
    let old=xwire::reply(&crate::check_design(design.clone(),vocab));
    if import_loan(|work|k::forma_import_charge(&tab,work).unwrap())!=0{return Err(exhausted())}
    let axis=input.fold(0,&tab,&mut buf);
    let obs=xwire::reply(&axis);
    let raw=crate::loan(|dst|k::forma_import_axis(&old,&obs,dst).unwrap());
    if !raw.is_empty(){
        let mut v=View(&raw);
        return Err(match v.word(){
            1=>axis.err().unwrap().remove(v.word() as usize),
            2=>Diagnostic::new("forma-import-axis",String::from_utf8(v.0.to_vec()).unwrap(),1,1),
            _=>unreachable!()
        })
    }
    loop{
        match import_loan(|work|k::forma_import_reverse(s,&mut tab,work).unwrap()){
            0=>break,u32::MAX=>tab.resize(2*tab.len(),0),_=>return Err(exhausted())
        }
    }
    'rounds:loop{
        match import_loan(|work|k::forma_import_round(s,&mut tab,work).unwrap()){
            0=>break,1=>{},_=>return Err(exhausted())
        }
        let errors=xwire::reply(&input.fold(1,&tab,&mut buf));
        let mut q=vec![];
        loop{
            let action=import_loan(|work|k::forma_import_narrow(s,&old,&errors,&q,&mut tab,&mut buf,work).unwrap());
            match action{
                0|4=>{
                    input.notes(&errors,&mut tab,&mut pool);
                    if action==0{break 'rounds}
                    continue 'rounds
                }
                1=>return Err(exhausted()),
                2|3=>q=xwire::reply(&input.fold(action,&tab,&mut buf)),
                u32::MAX=>buf.resize(2*buf.len(),0),
                _=>unreachable!()
            }
        }
    }
    Ok(kinds::unpack(s,&pool,&tab))
}

pub(super) fn settle(tokens:&mut Vec<Mapped>,sources:&[(String,Vec<Unmapped>)],(axes,owned):(&[(String,Vec<String>)],&[&str]),design:&Design,vocab:&Vocab,unmapped:&mut Vec<Unmapped>)->Result<usize,Vec<Diagnostic>>{
    let why=landing(tokens,axes,owned,design,vocab).map_err(|d|vec![d])?;
    let s=xwire::sources(tokens,sources);
    let mask:Vec<_>=why.iter().map(|w|w.is_some() as u8).collect();
    let mut tab=vec![0;7*sources.len()+3];
    let raw=crate::loan(|dst|k::forma_import_settle(&s,&mask,&mut tab,dst).unwrap());
    let mut v=View(&raw);let moved=v.word();let mut kept=vec![];
    while !v.0.is_empty(){
        let i=v.word() as usize;let j=v.word();
        if j==u32::MAX{kept.push(tokens[i].clone());continue}
        unmapped.push(Unmapped{why:why[i].as_ref().unwrap().clone(),token:Some(tokens[i].name.clone()),
            ..sources[j as usize].1[v.word() as usize].clone()})
    }
    *tokens=kept;
    Ok(moved as usize)
}
