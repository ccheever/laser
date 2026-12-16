use super::*;
use tree_k::ffi as k;

type Walk = Vec<u32>;
struct RawCursor {
    walk: Walk,
    text: TextScan,
}

enum Cursor {
    Measured { walk: [u32; 5] },
    MeasuredNested(Box<Walk>),
    Raw(Box<RawCursor>),
}

pub struct BoxChildren(Cursor);
impl BoxChildren {
    fn storage(walk: [u32; 5]) -> Self {
        Self(if walk[0] == 0 {
            Cursor::Measured { walk }
        } else {
            Cursor::Raw(Box::new(RawCursor {walk:walk.into(), text:TextScan::default()}))
        })
    }
    fn words(&self) -> &[u32] {
        match &self.0 {
            Cursor::Measured {walk} => walk,
            Cursor::MeasuredNested(w) => w,
            Cursor::Raw(r) => &r.walk,
        }
    }
    pub fn new(node: NodeKey) -> Self {
        let mut walk = [0;5];
        assert!(k::la_box_children_new(&mut walk,node.index,node.generation).unwrap());
        Self::storage(walk)
    }
    pub fn measured(node: NodeKey) -> Self {
        let mut walk = [0;5];
        assert!(k::la_box_children_measured(&mut walk,node.index,node.generation).unwrap());
        Self::storage(walk)
    }
    pub fn restarted(&self,node:NodeKey) -> Self {
        let mut walk = [0;5];
        assert!(k::la_box_children_restarted(self.words(),&mut walk,node.index,node.generation).unwrap());
        Self::storage(walk)
    }
    pub fn has_raw_text(&self,tree:&dyn LayoutTree,node:NodeKey) -> bool {
        if k::la_box_children_scan_text(self.words()).unwrap()==0 {return false}
        k::la_box_children_has_raw_text(self.words(),tree.text(node).len() as u64).unwrap()
    }
    pub fn scan_text(&mut self, tree:&dyn LayoutTree,node:NodeKey) -> Option<bool> {
        if k::la_box_children_scan_text(self.words()).unwrap()==0 {return Some(false)}
        let Cursor::Raw(raw)=&mut self.0 else { unreachable!() };
        raw.text.step(tree,node)
    }
    pub fn step(&mut self,tree:&dyn LayoutTree) -> Option<Option<NodeKey>> {
        let mut q=[0;3];
        let op=k::la_box_children_request(self.words(),&mut q).unwrap();
        let node=NodeKey{index:q[0],generation:q[1]};
        let mut scan=0;
        let mut child=None;
        match op {
            0=>return None,
            5=>scan=self.scan_text(tree,node).map_or(2,u32::from),
            6=>child=tree.children(node).get(q[2] as usize).copied(),
            _=>unreachable!(),
        }
        let display=child.map_or(0,|c|tree.style(c).display as u32);
        let c=child.unwrap_or_default();
        let mut item=[0;2];
        loop {
            let w:&mut [u32]=match &mut self.0 {
                Cursor::Measured{walk}=>walk,
                Cursor::MeasuredNested(w)=>w,
                Cursor::Raw(raw)=>&mut raw.walk,
            };
            match k::la_box_children_step(w,scan,child.is_some(),c.index,c.generation,display,&mut item).unwrap() {
                1=>return Some(None),
                2|3=>return Some(Some(NodeKey{index:item[0],generation:item[1]})),
                4=>match &mut self.0 {
                    Cursor::Measured{walk}=>self.0=Cursor::MeasuredNested(Box::new(walk.to_vec())),
                    Cursor::MeasuredNested(w)=>w.resize(w.len()+3,0),
                    Cursor::Raw(raw)=>raw.walk.resize(raw.walk.len()+3,0),
                },
                _=>unreachable!()
            }
        }
    }
}
