use super::*;
#[allow(unused_imports, dead_code)]
mod patch_api {include!(concat!(env!("OUT_DIR"),"/patch.rs"));}

pub(super) struct RunPatch(core::cell::RefCell<patch_api::host::Session>);

// An ABI buffer only lives across the consuming call. All durable
// storage including the UTF-8 pool belongs to CpRowsPatch.
pub(super) struct View {
    pub triples:Vec<u64>,
    pub len:usize,
    ends:Vec<u64>,
    text:Vec<u8>,
}
impl View {
    pub(super) fn inserted(&self)->impl ExactSizeIterator<Item=(usize,&str)>{
        let mut start=0;
        self.ends.chunks_exact(2).map(move |a|{
            let end=a[1] as usize;
            let name=core::str::from_utf8(&self.text[start..end]).unwrap();
            start=end;
            (a[0] as usize,name)
        })
    }
}
pub(super) fn triples(runs:&[(usize,usize,usize)])->Vec<u64>{
    runs.iter().flat_map(|&(a,b,c)|[a as u64,b as u64,c as u64]).collect()
}
impl RunPatch{
    pub(super) fn new(len:usize,spans:&[u64],added:&[u64],keyed:&[(usize,Keyed)])->Self {
        let mut ends=Vec::new();
        let mut text=Vec::new();
        for a in added.chunks_exact(2) {
            text.extend_from_slice(keyed[a[1] as usize].1.identity.as_bytes());
            ends.extend([a[0],text.len().try_into().unwrap()]);
        }
        let mut store=patch_api::host::Session::new(1).unwrap();
        store.create(0).unwrap();
        assert!(store.seal(0,len.try_into().unwrap(),spans,&ends,&text).unwrap());
        Self(core::cell::RefCell::new(store))
    }
    pub(super) fn view(&self)->View{
        let mut store=self.0.borrow_mut();
        let mut field=|i|store.measure(0,i).unwrap() as usize;
        let mut view=View{len:field(0),triples:vec![0;field(1)],ends:vec![0;field(2)],text:vec![0;field(3)]};
        assert!(store.view(0,&mut view.triples,&mut view.ends,&mut view.text).unwrap());
        view
    }
    pub(super) fn map_old(&self,old_idx:usize)->Option<usize>{
        self.0.borrow_mut().position(0,old_idx as u64).unwrap().checked_sub(1).map(|p|p as usize)
    }
    pub(super) fn index_of(&self,id:&str,old_at:&index::PositionMap)->Option<usize>{
        self.0.borrow_mut().lookup(0,id.as_bytes(),old_at.get(id).map_or(u64::MAX,|i|i as u64)).unwrap().checked_sub(1).map(|p|p as usize)
    }
    pub(super) fn identities<'a>(&self,kept:&'a [Kept],patch:&'a [(String,Option<Kept>)])->Vec<&'a str>{
        let view=self.view();
        let mut selected=vec![0;view.len];
        let mut loans=index::PositionMap::default();
        for (i,(name,_)) in patch.iter().enumerate(){loans.insert(name,i);}
        let mut names=Vec::new();
        let inserted:Vec<_>=view.inserted().map(|(i,name)|{
            names.push(patch[loans.indexed(name)].0.as_str());
            i as u64
        }).collect();
        assert_eq!(abi::cp_rows_identities(&view.triples,&inserted,kept.len() as u64,&mut selected).unwrap(),0);
        selected.into_iter().map(|i|{
            let i=i as usize;
            if i<kept.len(){kept[i].identity.as_str()}else{names[i-kept.len()]}
        }).collect()
    }
}
impl Rows {
    pub(super) fn structure_runs(&self,turn:&Turn<'_>,runs:&[(usize,usize,usize)],new_len:usize,keyed:&[(usize,Keyed)],tracker:&Recurring<'_>,patch:&mut Patch)->(Vec<Placed<Value>>,Vec<(usize,Placed<Value>)>){
        let facts:Vec<_>=keyed.iter().flat_map(|(i,k)|[*i as u64,self.at.get(&k.identity).map_or(u64::MAX,|i|i as u64)]).collect();
        let n=runs.len()+keyed.len();
        let mut sorted=vec![0;3*n];
        let mut by_old=vec![0;3*n];
        let mut additions=vec![0;facts.len()];
        let mut gone=vec![0;2*(n+1)];
        let mut flags=vec![0;n];
        let mut counts=[0;4];
        assert_eq!(abi::cp_rows_structure_runs(self.kept.len() as u64,new_len as u64,&triples(runs),&facts,&mut sorted,&mut by_old,&mut additions,&mut gone,&mut flags,&mut counts).unwrap(),0);
        #[cfg(debug_assertions)]
        tracker.1.set(tracker.1.get()+counts[3]);
        let mut edits=Vec::new();
        let mut placed=Vec::new();
        let sorted=&sorted[..3*counts[0] as usize];
        let gone=&gone[..2*counts[2] as usize];
        let flags=&flags[..counts[0] as usize];
        let mut cursor=[0;5];
        loop {
            let action=abi::cp_rows_edit(sorted,gone,flags,new_len as u64,counts[1],&mut cursor).unwrap();
            match action {
                0=>break,
                1=>{
                    let k=&self.kept[cursor[2] as usize];
                    for &slot in &k.payload.slots(){
                        subtree(turn,slot,&mut patch.dropped);
                        edits.push(Placed::Delete(slot));
                    }
                    patch.replaced.push(prefix(&self.path,&k.identity));
                    patch.kept.push((k.identity.clone(),None));
                }
                2=>{
                    let id=self.kept[cursor[2] as usize].payload.slot(0);
                    edits.push(Placed::Move{id,to:u32::try_from(cursor[3]).unwrap()});
                    placed.push((cursor[4] as usize,Placed::Move{id,to:u32::try_from(cursor[4]).unwrap()}));
                }
                _=>unreachable!(),
            }
        }
        patch.runs=Some(RunPatch::new(new_len,sorted,&additions[..2*counts[1] as usize],keyed));
        (edits,placed)
    }
}
impl Recurring<'_>{
    fn query(&self,op:u32,present:bool,same:bool,own:bool,appending:bool)->bool{
        let r=abi::cp_rows_recurring(op,present,same,own,self.0.width==Some(1),self.0.duplicates,self.0.positions,appending).unwrap();
        if r&2!=0{self.visit();}
        r&1!=0
    }
}
impl exact_core_regions::template::Kept for Recurring<'_>{
    fn identity(&self,index:usize,key:&Value)->Option<String>{
        let k=self.0.kept.get(index);
        self.query(0,k.is_some(),k.is_some_and(|v|abi::cp_rows_key_equal(&key_wire(&v.key()),&key_wire(key)).unwrap()),false,false).then(||k.unwrap().identity.clone())
    }
    fn stands(&self,index:usize,item:&Value)->Option<usize>{
        let k=self.0.kept.get(index);
        self.query(1,k.is_some(),k.is_some_and(|v|same_item(&v.item(),item)),k.is_some_and(|v|v.batch.row()[3]!=0),false).then(||k.unwrap().batch.row()[2] as usize)
    }
    fn at(&self,index:usize)->&str{
        assert!(self.query(2,index<self.0.kept.len(),false,false,false));
        &self.0.kept[index].identity
    }
    fn unique_len(&self,appending:bool)->Option<usize>{
        self.query(3,false,false,false,appending).then_some(self.0.kept.len())
    }
    fn identity_index(&self,id:&str)->Option<usize>{
        let found=self.0.at.get(id);
        self.query(4,found.is_some(),false,false,false).then(||found.unwrap())
    }
}

pub(super) fn same_item(a:&Value,b:&Value)->bool{
    fn value_view(v:&Value)->(u32,u64,&[u8]){
        match v {
            Value::Number(x)=>(0,x.to_bits(),&[]),
            Value::Bool(x)=>(1,u64::from(*x),&[]),
            Value::HeapStr(_)=>(2,v.str_identity().unwrap(),&[]),
            Value::InlineStr(_)=>(3,0,v.as_str().unwrap().as_bytes()),
            Value::Unit=>(4,0,&[]),
            Value::Option(None)=>(5,0,&[]),
            Value::Option(Some(x))=>(6,alloc::rc::Rc::as_ptr(x) as usize as u64,&[]),
            Value::List(x)=>(7,x.addr() as u64,&[]),
            Value::Record(x)=>(8,x.addr() as u64,&[]),
        }
    }
    let (a,l,x)=value_view(a);
    let (b,r,y)=value_view(b);
    abi::cp_rows_identical(a,b,l,r,x,y).unwrap()
}
