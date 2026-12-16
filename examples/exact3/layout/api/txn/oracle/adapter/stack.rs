// The scalar journal is the K record. Only values that require access
// to typed provider objects have a Rust payload in the parallel loan.
type Wire=txn_k::LaTxnUndo;
fn txn_pack(k:NodeKey)->u64 {u64::from(k.index)|(u64::from(k.generation)<<32)}
fn txn_key(v:u64)->NodeKey {NodeKey{index:v as u32,generation:(v>>32) as u32}}
trait TxnSlot:Sized {
    type Payload;
    const UNDO:bool;
    fn encode(self)->(Wire,Self::Payload);
    fn decode(r:Wire,p:Self::Payload)->Self;
}
impl TxnSlot for NodeKey {
    type Payload=();
    const UNDO:bool=false;
    fn encode(self)->(Wire,()) {(Wire{key:txn_pack(self),..Default::default()},())}
    fn decode(r:Wire,_:())->Self {txn_key(r.key)}
}
enum TxnPayload {
    None,
    Fields(Box<crate::style::NodeFieldsSnapshot>),
    Removed(Box<crate::style::RemovedNode>,Option<Box<ObservedNode>>,Option<(SpaceId,Solver,FragmentId)>),
    Observed(Option<Box<ObservedNode>>),
    Root(Option<(SpaceId,Solver,FragmentId)>),
    Patch(Option<(FragmentId,Vec<NodeKey>)>),
    Chain(Vec<NodeKey>),
}
impl TxnSlot for TxnUndo {
    type Payload=TxnPayload;
    const UNDO:bool=true;
    fn encode(self)->(Wire,TxnPayload) {
        use TxnUndo::*;
        let mut r=Wire{parent:u64::MAX,..Default::default()};
        let mut parent=None;
        let (tag,key,payload)=match self {
            Insert{key,grew_slots,parent_epoch}=>{
                r.saved=grew_slots.into();parent=parent_epoch;(1,key,TxnPayload::None)
            }
            Fields{key,snapshot,parent_epoch}=>{parent=parent_epoch;(2,key,TxnPayload::Fields(snapshot))}
            Epoch{key,old_epoch}=>{r.epoch=old_epoch.0;(3,key,TxnPayload::None)}
            Reparent{key,old_parent,old_index,old_parent_epoch,new_parent,new_parent_epoch}=>{
                r.parent=old_parent.map_or(u64::MAX,txn_pack);
                r.member=old_parent.is_some().into();
                r.saved=old_index.map_or(u64::from(u32::MAX),|i|i as u64);
                r.class=old_index.is_some().into();
                r.epoch=old_parent_epoch.map_or(0,|e|e.0);
                r.source=old_parent_epoch.is_some().into();
                r.detail=txn_pack(new_parent);r.progress=new_parent_epoch.0;
                (4,key,TxnPayload::None)
            }
            Remove{removed,observed,accepted_root}=>(5,removed.key(),TxnPayload::Removed(removed,observed,accepted_root)),
            Observed{key,old}=>(6,key,TxnPayload::Observed(old)),
            ObservedHeader{key,parent_epoch,parent_run}=>{
                r.epoch=parent_epoch.0;r.saved=parent_run;(7,key,TxnPayload::None)
            }
            AcceptedRoot{key,old}=>(8,key,TxnPayload::Root(old)),
            PatchedLive{key,old}=>(9,key,TxnPayload::Patch(old)),
            PatchedChain{key,chain}=>(10,key,TxnPayload::Chain(chain)),
            AcceptedLegacy(old)=>{
                r.saved=old.map_or(0,|id|(1u64<<32)|u64::from(id.0));
                (11,txn_key(0),TxnPayload::None)
            }
        };
        r.tag=tag;r.key=txn_pack(key);
        if let Some((p,e))=parent {r.member=1;r.parent=txn_pack(p);r.epoch=e.0;}
        (r,payload)
    }
    fn decode(r:Wire,p:TxnPayload)->Self {
        let key=txn_key(r.key);
        let parent_epoch=(r.member!=0).then(|| (txn_key(r.parent),Epoch(r.epoch)));
        match (r.tag,p) {
            (1,TxnPayload::None)=>Self::Insert{key,grew_slots:r.saved!=0,parent_epoch},
            (2,TxnPayload::Fields(snapshot))=>Self::Fields{key,snapshot,parent_epoch},
            (3,TxnPayload::None)=>Self::Epoch{key,old_epoch:Epoch(r.epoch)},
            (4,TxnPayload::None)=>Self::Reparent{key,old_parent:(r.member!=0).then(||txn_key(r.parent)),
                old_index:(r.class!=0).then_some(r.saved as usize),old_parent_epoch:(r.source!=0).then_some(Epoch(r.epoch)),
                new_parent:txn_key(r.detail),new_parent_epoch:Epoch(r.progress)},
            (5,TxnPayload::Removed(removed,observed,accepted_root))=>Self::Remove{removed,observed,accepted_root},
            (6,TxnPayload::Observed(old))=>Self::Observed{key,old},
            (7,TxnPayload::None)=>Self::ObservedHeader{key,parent_epoch:Epoch(r.epoch),parent_run:r.saved},
            (8,TxnPayload::Root(old))=>Self::AcceptedRoot{key,old},
            (9,TxnPayload::Patch(old))=>Self::PatchedLive{key,old},
            (10,TxnPayload::Chain(chain))=>Self::PatchedChain{key,chain},
            (11,TxnPayload::None)=>Self::AcceptedLegacy((r.saved>>32!=0).then_some(FragmentId(r.saved as u32))),
            _=>unreachable!()
        }
    }
}
struct TxnBlock<T:TxnSlot> {
    rows:Vec<Wire>, views:Vec<T::Payload>, size:u32,
}
impl<T:TxnSlot> Default for TxnBlock<T> {
    fn default()->Self {Self{rows:Vec::new(),views:Vec::new(),size:0}}
}
impl<T:TxnSlot> TxnBlock<T> {
    fn transfer(&mut self,op:u32,row:&mut [Wire;1]) {
        if self.rows.is_empty() {self.rows.resize(CHUNK,Wire::default());}
        let size=txn_k::la_txn_stack(T::UNDO,op,self.size,&mut self.rows,row).unwrap();
        assert_ne!(size,u32::MAX);
        self.size=size;
    }
}
pub(crate) struct Chunked<T:TxnSlot> {
    full:Vec<TxnBlock<T>>, top:TxnBlock<T>,
    // A mutable borrow temporarily withdraws the last row. The next
    // operation publishes any edit (including a PatchedChain change).
    loan:Option<T>,
}
impl<T:TxnSlot> Default for Chunked<T> {
    fn default()->Self {Self{full:Vec::new(),top:Default::default(),loan:None}}
}
impl<T:TxnSlot> Chunked<T> {
    fn chunk_action(&self,op:u32)->u32 {
        txn_k::la_txn_chunk(op,self.top.size,self.full.len().try_into().unwrap(),
            self.full.capacity().try_into().unwrap()).unwrap()
    }
    fn put(&mut self,value:T) {
        if self.chunk_action(0)==3 {self.full.push(core::mem::take(&mut self.top));}
        let (row,payload)=value.encode();
        self.top.transfer(0,&mut [row]);
        self.top.views.push(payload);
    }
    fn publish(&mut self) {if let Some(value)=self.loan.take(){self.put(value);}}
    pub(crate) fn push(&mut self,value:T) {self.publish();self.put(value);}
    pub(crate) fn pop(&mut self)->Option<T> {
        self.publish();
        match self.chunk_action(1) {
            0=>return None,
            2=>self.top=self.full.pop().unwrap(),
            _=>{}
        }
        let mut row=[Wire::default()];
        self.top.transfer(1,&mut row);
        Some(T::decode(row[0],self.top.views.pop().unwrap()))
    }
    pub(crate) fn last_mut(&mut self)->Option<&mut T> {
        if self.loan.is_none() {self.loan=self.pop();}
        self.loan.as_mut()
    }
    pub(crate) fn len(&self)->usize {
        txn_k::la_txn_chunk_length(self.top.size,self.full.len().try_into().unwrap()).unwrap() as usize
            +usize::from(self.loan.is_some())
    }
    pub(crate) fn is_empty(&self)->bool {self.loan.is_none() && self.chunk_action(1)==0}
    fn settle(&mut self) {
        debug_assert!(self.is_empty());
        if self.chunk_action(2)==4 {self.full=Vec::new();}
    }
}
