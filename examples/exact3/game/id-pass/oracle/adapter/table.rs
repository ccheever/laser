#[derive(Default)]
pub struct ProducerIdTable {
    ranges: Vec<u32>,
    names: Vec<u8>,
    pub(crate) records: Vec<IdRecord>,
    pub(crate) rows: Vec<u32>,
    pub(crate) keys: Vec<u8>,
}
impl ProducerIdTable {
    pub fn new()->Self {Self::default()}
    pub fn reserve_producer(&mut self,producer:impl Into<String>,base:u32,capacity:u32)->Result<(),IdError>{
        let producer=producer.into();
        let n=self.ranges.len();
        self.ranges.resize(n+5,0);
        let result=laser_k::idp_reserve(&mut self.ranges,base,capacity,self.names.len().try_into().unwrap(),producer.len().try_into().unwrap()).unwrap();
        if result==0 {self.names.extend_from_slice(producer.as_bytes());return Ok(())}
        self.ranges.truncate(n);
        Err(match result>>32 {
            1=>IdError::ZeroId,
            2=>IdError::IdOverflow(result as u32),
            6=>IdError::OverlappingBase{producer,base},
            _=>unreachable!()
        })
    }
    pub fn register(&mut self,producer:&str,owner:Owner,opaque:bool)->Result<u32,IdError>{
        let id=laser_k::idp_register(&mut self.ranges,&self.names,producer.as_bytes()).unwrap();
        if id==0 {return Err(IdError::RangeExhausted{producer:producer.to_owned()})}
        let start=self.keys.len();
        let (kind,a,b,key)=match &owner {
            Owner::Entity(e)=>(0,e.index,e.generation,&[][..]),
            Owner::Instance{scope,key}=>(1,scope.0,scope.1,key.as_ref())
        };
        self.keys.push(kind);
        self.keys.extend(a.to_be_bytes());
        self.keys.extend(b.to_be_bytes());
        self.keys.extend_from_slice(key);
        self.rows.extend([id,opaque.into(),start.try_into().unwrap(),(self.keys.len()-start).try_into().unwrap()]);
        self.records.push(IdRecord{id,producer:producer.to_owned(),owner,opaque});
        Ok(id)
    }
    pub fn get(&self,id:u32)->Option<&IdRecord>{
        self.records.get(laser_k::idp_get(&self.rows,id).unwrap() as usize)
    }
    pub fn has_translucent(&self,predicate:impl Fn(&Owner)->bool)->bool{
        self.records.iter().any(|r|!r.opaque && predicate(&r.owner))
    }
}
