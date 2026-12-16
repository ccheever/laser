// Reach the full ABI size before reporting an exhausted output loan.
pub(crate) fn grow_loan(current:usize, extra:usize)->usize {
    let next=current.saturating_mul(2).max(current.saturating_add(extra)).min(u32::MAX as usize);
    assert!(next>current,"CLI output exhausted the u32 slice");
    next
}
// The CLI lends initialized storage. K owns the cursor, row lengths,
// transaction selection, compaction and publication of each value.
pub(crate) struct Payloads {
    rows: Vec<cli_k::CliPayload>,
    bytes: Vec<u8>,
}
impl Payloads {
    pub(crate) fn new(count:usize) -> Self {
        Self{rows:vec![Default::default();count+1],bytes:Vec::new()}
    }
    pub(crate) fn rows_count(&self)->usize {self.rows.len()-1}
    pub(crate) fn slots(count:usize)->Self {
        let mut table=Self::new(2*count);
        table.bytes.resize(1,0);
        assert!(cli_k::cli_payload_init(count.try_into().unwrap(),&mut table.rows,&mut table.bytes).unwrap());
        table
    }
    pub(crate) fn put(&mut self, id:u32, value:&Value) {
        let wire=prefix(value);
        loop {
            match cli_k::cli_payload_put(id,&wire,&mut self.rows,&mut self.bytes).unwrap() {
                1=>return,
                2=>self.bytes.resize(grow_loan(self.bytes.len(),wire.len()),0),
                other=>panic!("invalid payload write {id} ({other})"),
            }
        }
    }
    pub(crate) fn wire(&self, id:u32) -> Option<&[u8]> {
        let span=cli_k::cli_payload_get(id,&self.rows,self.bytes.len().try_into().unwrap()).unwrap();
        let size=span as u32 as usize;
        let start=(span>>32) as usize;
        (size!=0).then(||&self.bytes[start..start+size])
    }
    pub(crate) fn get(&self,id:u32)->Option<Value> {
        self.wire(id).map(|mut bytes|unprefix(&mut bytes))
    }
    pub(crate) fn snapshot(&self, state:&[u32]) -> Self {
        let mut next=Self::new(self.rows.len()-1);
        // Each uninitialized slot can need one byte of its own when
        // K expands the shared Unit. The head counts all stored bytes.
        let capacity=self.rows[0].start as usize + self.rows_count()/2;
        next.bytes.resize(capacity.min(u32::MAX as usize),0);
        assert!(cli_k::cli_payload_snapshot(state,&self.rows,&self.bytes,&mut next.rows,&mut next.bytes).unwrap());
        next
    }
}

// Decode only K-published values into the exact_plan ABI.
fn unprefix(s:&mut &[u8])->Value {
    fn take<'a>(s:&mut &'a [u8], n:usize)->&'a [u8] {
        let (part,rest)=s.split_at(n);
        *s=rest;
        part
    }
    fn word(s:&mut &[u8])->usize {
        u32::from_le_bytes(take(s,4).try_into().unwrap()) as usize
    }
    let tag=take(s,1)[0];
    match tag {
        0=>Value::Number(f64::from_bits(u64::from_le_bytes(take(s,8).try_into().unwrap()))),
        1=>Value::Bool(take(s,1)[0]!=0),
        2=>{
            let n=word(s);
            Value::str(std::str::from_utf8(take(s,n)).unwrap())
        }
        3=>Value::Option(None),
        4=>Value::Unit,
        5=>Value::some(unprefix(s)),
        13=>Value::record((0..word(s)).map(|_|unprefix(s)).collect()),
        14=>Value::list((0..word(s)).map(|_|unprefix(s)).collect()),
        _=>unreachable!(),
    }
}
