use crate::{Design,Token,k,xwire,Vocab};
use super::{Mapped,Offer};

pub(super) struct Reach{
    data:Vec<u8>,
    roles:Vec<u8>,
    table:Vec<u32>,
}
impl Reach{
    pub(super) fn contains(&self,name:&str)->bool{
        k::forma_import_reaches(&self.data,&self.roles,name.as_bytes(),&self.table).unwrap()
    }
    pub(super) fn new(design:&Design,roles:&[(String,bool)],tokens:&[Mapped],offered:&[Offer],holds:Option<&dyn Fn(Option<&Mapped>,Option<&Token>)->bool>)->Self{
        let data=xwire::packet(design,&Vocab::default(),tokens,&[],&[],offered);
        let roles=xwire::roles(roles);
        let mut table=vec![0;64+16*(design.tokens.len()+tokens.len())+roles.len()];
        let n=loop{
            let n=k::forma_import_graph(&data,&roles,holds.is_some(),&mut table).unwrap();
            if n!=u32::MAX{break n}
            table.resize(2*table.len(),0)
        };
        let mut seeds=vec![];
        for i in 0..n{
            let pair=k::forma_import_pair(&table,i).unwrap();
            let m=(pair as u32).checked_sub(1).map(|i|&tokens[i as usize]);
            let d=((pair>>32) as u32).checked_sub(1).map(|i|&design.tokens[i as usize]);
            seeds.push(holds.unwrap()(m,d) as u8)
        }
        assert_ne!(k::forma_import_mark(&seeds,&mut table).unwrap(),u32::MAX);
        Self{data,roles,table}
    }
    pub(super) fn split(&self)->Vec<u8>{
        crate::loan(|dst|k::forma_import_split(&self.data,&self.table,dst).unwrap())
    }
}
pub(super) fn names_reaching(design:&Design,roles:&[(String,bool)],tokens:&[Mapped],holds:&dyn Fn(Option<&Mapped>,Option<&Token>)->bool)->Reach{
    Reach::new(design,roles,tokens,&[],Some(holds))
}
