#[derive(Default)]
pub struct ProducerIdTable {
    state: laser_k::IdpTable,
    ranges: Vec<u32>,
    names: Vec<u8>,
    pub(crate) records: Vec<IdRecord>,
    pub(crate) index: Vec<u32>,
    pub(crate) rows: Vec<u32>,
    pub(crate) keys: Vec<u8>,
}
impl ProducerIdTable {
    pub fn new()->Self {Self{state:laser_k::idp_table_new().unwrap(),..Self::default()}}
    pub fn reserve_producer(&mut self,producer:impl Into<String>,base:u32,capacity:u32)->Result<(),IdError>{
        let producer=producer.into();
        let bytes=u32::try_from(producer.len()).map_err(|_|IdError::InvalidGeometry("producer exceeds the K slice limit"))?;
        let credit=laser_k::idp_table_credit(self.state,true,bytes,true).unwrap();
        if credit.ranges==self.state.ranges {return Err(IdError::InvalidGeometry("range table exceeds the K slice limit"));}
        self.ranges.resize(credit.ranges as usize,0);
        self.names.resize(credit.names as usize,0);
        let result=laser_k::idp_table_reserve(&mut self.ranges,&mut self.names,producer.as_bytes(),
            base,capacity,self.state.names).unwrap();
        self.state=laser_k::idp_table_credit(self.state,true,bytes,result.tag==0).unwrap();
        self.ranges.truncate(self.state.ranges as usize);
        self.names.truncate(self.state.names as usize);
        crate::encoding::value(result,&producer,&[]).map(|_|())
    }
    pub fn register(&mut self,producer:&str,owner:Owner,opaque:bool)->Result<u32,IdError>{
        let (kind,a,b,key)=owner_parts(&owner);
        let bytes=u32::try_from(key.len()).map_err(|_|IdError::InvalidGeometry("owner key exceeds the K slice limit"))?;
        let credit=laser_k::idp_table_credit(self.state,false,bytes,true).unwrap();
        if credit.rows==self.state.rows || u32::try_from(producer.len()).is_err() {return Err(IdError::InvalidGeometry("owner table exceeds the K slice limit"));}
        self.rows.resize(credit.rows as usize,0);
        self.keys.resize(credit.keys as usize,0);
        let result=laser_k::idp_table_add(&mut self.ranges,&self.names,producer.as_bytes(),
            &mut self.rows[self.state.rows as usize..],&mut self.keys[self.state.keys as usize..],
            self.state.keys,kind,a,b,key,opaque).unwrap();
        self.state=laser_k::idp_table_credit(self.state,false,bytes,result.tag==0).unwrap();
        self.rows.truncate(self.state.rows as usize);
        self.keys.truncate(self.state.keys as usize);
        let id=crate::encoding::value(result,producer,&[])?;
        let previous=self.index.len() as u32;
        let words=laser_k::idp_index_credit(&self.index,id).unwrap();
        self.index.resize(words as usize,0);
        let used=laser_k::idp_index(&mut self.index,previous,id,self.records.len() as u32).unwrap();
        assert_eq!(used,words);
        self.records.push(IdRecord{id,producer:producer.to_owned(),owner,opaque});
        Ok(id)
    }
    pub fn get(&self,id:u32)->Option<&IdRecord>{
        self.records.get(laser_k::idp_get(&self.index,id).unwrap() as usize)
    }
    pub fn has_translucent(&self,predicate:impl Fn(&Owner)->bool)->bool{
        let mut op=laser_k::IdpPredicate::default();
        let mut matched=false;
        loop {
            op=laser_k::idp_predicate(&self.rows,op,matched).unwrap();
            match op.request {
                1=>matched=predicate(&self.records[op.slot as usize].owner),
                tag=>return tag==2
            }
        }
    }
}

pub(crate) fn owner_parts(owner:&Owner)->(u32,u32,u32,&[u8]){
    match owner {
        Owner::Entity(e)=>(0,e.index,e.generation,&[]),
        Owner::Instance{scope,key}=>(1,scope.0,scope.1,key.as_ref())
    }
}
