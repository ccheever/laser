/// Request names in first occurrence order.
pub fn name(decls:&[Decl],token:impl Fn(&str)->Option<String>)->Names{
    let n=decls.len();
    let mut table=vec![0;6*n+3];
    let s=crate::xwire::declarations(decls,None,&[],&[]);
    let mut vars=vec![0;n];
    assert_eq!(k::forma_import_names(&s,true,&mut table,&mut vars).unwrap() as usize,n);
    let mut proposed=vec![None;n];
    for (i,&j) in vars.iter().enumerate(){if i==j as usize{proposed[i]=token(&decls[i].1)}}
    let s=crate::xwire::declarations(decls,None,&proposed,&[]);
    let mut taken=vec![0;n];
    assert_eq!(k::forma_import_names(&s,false,&mut table,&mut taken).unwrap() as usize,n);
    let mut result=Names::default();
    for (i,&j) in vars.iter().enumerate(){
        if i!=j as usize{continue}
        let var=decls[i].1.clone();
        match taken[i]{
            u32::MAX=>{result.aux.insert(var);}
            x if x==j=>{result.order.push(var.clone());result.names.insert(var,proposed[i].take().unwrap());}
            x=>{result.collided.insert(var,decls[x as usize].1.clone());}
        }
    }
    result
}

struct Book{
    data:Vec<u8>,tab:Vec<u32>,order:Vec<u32>,memo:Vec<u32>,colors:Vec<Option<String>>
}
impl Book{
    fn new(decls:&[Decl],names:&Names,themes:&[String])->Self{
        let data=crate::xwire::declarations(decls,Some(names),&[],themes);
        let n=decls.len();let m=decls.iter().map(|d|d.3.len()).sum::<usize>();
        let mut tab=vec![0;4+6*n+11*(2*m+1)];
        let mut order=vec![0;m];
        let count=k::forma_import_winners(&data,&mut tab,&mut order).unwrap() as usize;
        assert!(count<=order.len());order.truncate(count);
        Self{data,tab,order,memo:vec![0;522+5*n],colors:vec![None;n]}
    }
    fn resolve(&mut self,slot:u32,decls:&[Decl],literal:&dyn Fn(&str)->Option<String>){
        let mut first=true;let mut found=false;
        loop{
            let req=k::forma_import_seen(&self.data,slot,first,found,&mut self.tab,&mut self.memo).unwrap();
            if req==0{break}
            let i=req as usize-1;
            self.colors[i]=literal(&decls[i].2);
            found=self.colors[i].is_some();
            first=false
        }
    }
}
#[cfg(test)]
struct Read<'a>{
    decls:&'a [Decl],
    winners:BTreeMap<(Target,String),usize>,
    names:&'a Names,
    literal:&'a dyn Fn(&str)->Option<String>,
    memo:std::cell::RefCell<Option<Book>>
}
#[cfg(test)]
impl Read<'_>{
    fn seen(&self,at:&Target,var:&str)->(Option<(String,String)>,usize){
        let mut memo=self.memo.borrow_mut();
        let b=memo.get_or_insert_with(||Book::new(self.decls,self.names,&[]));
        let slot=k::forma_import_winner(&b.data,var.as_bytes(),at.0.as_deref().unwrap_or_default().as_bytes(),at.0.is_some(),at.1,&b.tab).unwrap();
        if let Some(i)=self.winners.get(&(at.clone(),var.to_owned())){assert_eq!(b.tab[slot as usize+2] as usize,*i+1)}
        if slot==0{return (None,0)}
        b.resolve(slot,self.decls,self.literal);
        let links=if b.memo[2]==u32::MAX{usize::MAX}else{b.memo[2] as usize};
        let Some(i)=b.memo[0].checked_sub(1) else{return (None,links)};
        let resolved=b.colors[i as usize].as_ref().unwrap();
        let written=b.memo[1].checked_sub(1).map_or(resolved,|j|&self.names.names[&self.decls[j as usize].1]);
        (Some((written.clone(),resolved.clone())),links)
    }
}

/// Resolve every target then emit the mapped tokens and declaration fates.
pub fn assemble(decls:&[Decl],names:&Names,themes:&[String],literal:&dyn Fn(&str)->Option<String>)->(Vec<Mapped>,Vec<Fate>){
    let mut b=Book::new(decls,names,themes);
    for i in 0..b.order.len(){b.resolve(b.order[i],decls,literal)}
    let mut g=vec![0;10+12*decls.len()];
    let mut links=vec![0;b.order.len()];
    assert_ne!(k::forma_import_cycles(&b.data,&b.order,&mut b.tab,&mut g,&mut links).unwrap(),u32::MAX);
    let s=crate::xwire::answers(b.data,&b.colors);
    let raw=crate::loan(|dst|k::forma_import_assemble(&s,&b.tab,&g,dst).unwrap());
    let mut v=View(&raw);
    let tokens=(0..v.word()).map(|_|Mapped{
        name:v.text(),value:v.text(),kind:None,
        whens:(0..v.word()).map(|_|(vec![("theme".into(),v.text())],v.text())).collect()
    }).collect();
    let fates=(0..v.word()).map(|_|match v.word(){
        0=>Fate::Mapped,1=>Fate::Collided(v.text()),2=>Fate::Superseded,3=>Fate::NotColour,
        4=>Fate::Aux,5=>Fate::Deep,6=>{let dark=v.word()!=0;Fate::Unresolved((super::optional(&mut v),dark))}
        _=>unreachable!()
    }).collect();
    (tokens,fates)
}
