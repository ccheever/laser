use super::*;
use tree_k::ffi as k;

// K edits one top frame and returns zero, one or two replacement frames.
// The stack allocation stays here, independent of K's slice length.
type Frame = [u64; 2];
struct Walk {
    header: [u32; 5],
    frames: Vec<Frame>,
}
fn key(w: &[u32; 5]) -> u64 {
    u64::from(w[2]) | (u64::from(w[3]) << 32)
}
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
            Cursor::Raw(Box::new(RawCursor {walk:Walk {
                header:walk,
                // Sign-extend the compact BEFORE_TEXT tag into the first raw frame.
                frames:vec![[key(&walk),walk[4] as i32 as i64 as u64]],
            }, text:TextScan::default()}))
        })
    }
    fn words(&self) -> &[u32] {
        match &self.0 {
            Cursor::Measured {walk} => walk,
            Cursor::MeasuredNested(w) => &w.header,
            Cursor::Raw(r) => &r.walk.header,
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
        let [parent,at]=match &self.0 {
            Cursor::Measured{walk}=>[key(walk),u64::from(walk[4])],
            Cursor::MeasuredNested(w)=>*w.frames.last()?,
            Cursor::Raw(raw)=>*raw.walk.frames.last()?,
        };
        let mut w=[0;8];
        if !k::la_tree_frame_open(self.words()[0]!=0,matches!(self.0,Cursor::Measured{..}),
                                  parent,at,&mut w).unwrap() {return None}
        let mut q=[0;3];
        let op=k::la_box_children_request(&w,&mut q).unwrap();
        let node=NodeKey{index:q[0],generation:q[1]};
        let mut scan=0;
        let mut child=None;
        match op {
            0=>return None,
            5=>scan=self.scan_text(tree,node).map_or(2,u32::from),
            6=>child=tree.children(node).get(usize::try_from(at).unwrap()).copied(),
            _=>unreachable!(),
        }
        let display=child.map_or(0,|c|tree.style(c).display as u32);
        let c=child.unwrap_or_default();
        let mut item=[0;2];
        let result=k::la_box_children_step(&mut w,scan,child.is_some(),c.index,c.generation,display,&mut item).unwrap();
        let mut out=[0;3];
        let depth=k::la_tree_frame_finish(&w,at,&mut out).unwrap();
        match &mut self.0 {
            Cursor::Measured{walk}=>match depth {
                0=>walk[4]=u32::MAX,
                1=>walk[4]=out[0].try_into().unwrap(),
                2=>self.0=Cursor::MeasuredNested(Box::new(Walk{
                    header:*walk,frames:vec![[parent,out[0]],[out[1],out[2]]],
                })),
                _=>unreachable!(),
            },
            cursor=>{
                let stack=match cursor {
                    Cursor::MeasuredNested(w)=>&mut w.frames,
                    Cursor::Raw(raw)=>&mut raw.walk.frames,
                    _=>unreachable!(),
                };
                stack.pop();
                if depth>=1 {stack.push([parent,out[0]])}
                if depth==2 {stack.push([out[1],out[2]])}
            }
        }
        match result {
            1=>Some(None),
            2|3=>Some(Some(NodeKey{index:item[0],generation:item[1]})),
            _=>unreachable!(),
        }
    }
}
