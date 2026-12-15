use super::*;
use core::ops::Range;
use tree_k::ffi as k;
#[cfg(test)]
const GROUP:usize=128;

#[derive(Clone,Copy,Default)]
pub(super) struct Ordinal {
    at:u32,
    length:u8,
    offset:u8,
}
impl SimpleTree {
    fn anchor_key(&self,child:NodeKey)->NodeKey {
        let o=self.node(child).ordinal;
        let index=k::la_tree_project_anchor(o.at,o.length.into(),child.index).unwrap();
        NodeKey{index,generation:self.slots[index as usize].0}
    }
    pub fn child_index(&self,child:NodeKey)->Option<usize> {
        let n=self.node(child);
        let o=n.ordinal;
        let head=if n.parent.is_some(){self.node(self.anchor_key(child)).ordinal.at}else{0};
        let answer=k::la_tree_project_index(n.parent.is_some(),o.at,o.length.into(),o.offset.into(),head).unwrap();
        (answer!=u32::MAX).then_some(answer as usize)
    }
    #[cfg(test)]
    fn group(&self,child:NodeKey)->Range<usize>{
        let a=self.node(self.anchor_key(child)).ordinal;
        a.at as usize..a.at as usize+a.length as usize
    }
    pub(super) fn append_child(&mut self,parent:NodeKey,child:NodeKey){
        let list=self.children(parent);
        let n=list.len();
        let head=list.last().map(|&last|self.anchor_key(last));
        let a=head.map(|h|self.node(h).ordinal).unwrap_or_default();
        let mut d=[0;4];
        assert!(k::la_tree_project_append(tree_count(n),head.unwrap_or_default().index,a.at,a.length.into(),&mut d).unwrap());
        let refused=self.unsupported_boxes(child)!=0;
        self.edit_refusal_flags(parent,|flags| flags.set(n,refused));
        self.node_mut(parent).children.push(child);
        if d[3]!=0 {self.node_mut(head.unwrap()).ordinal.length=d[3].try_into().unwrap();}
        self.node_mut(child).ordinal=Ordinal{at:d[0],length:d[1].try_into().unwrap(),offset:d[2].try_into().unwrap()};
        #[cfg(test)]
        { self.ordinal_writes+=1; }
    }
    pub(super) fn insert_at(&mut self,parent:NodeKey,i:usize,child:NodeKey,undo:Option<&mut AncestorUndo>){
        self.project(parent,child,0,i,undo)
    }
    pub(super) fn detach_at(&mut self,parent:NodeKey,child:NodeKey,undo:Option<&mut AncestorUndo>){
        self.project(parent,child,1,0,undo)
    }
    pub(super) fn move_at(&mut self,parent:NodeKey,child:NodeKey,to:usize,undo:Option<&mut AncestorUndo>){
        self.project(parent,child,2,to,undo)
    }
    fn project(&mut self,parent:NodeKey,child:NodeKey,op:u32,target:usize,undo:Option<&mut AncestorUndo>){
        let row=|k:NodeKey| 24+k.index as usize*56;
        let size=tree_count(self.slots.len()).checked_mul(56).and_then(|v|v.checked_add(24)).expect("tree slot storage exhausted");
        let mut m=vec![0;size as usize];
        m[1]=self.slots.len() as u64;
        let p=self.node(parent);
        let n=p.children.len();
        let base=tree_count(n).checked_add(1).expect("tree child storage exhausted") as usize;
        let mut h=vec![0;base];
        for (i,&key) in p.children.iter().enumerate() {
            h[i]=key.index as u64|((key.generation as u64)<<32);
            let r=row(key);
            let o=self.node(key).ordinal;
            m[r]=key.generation.into();
            m[r+1]=1;
            m[r+2]=parent.index as u64+1;
            m[r+22]=o.at.into();
            m[r+23]=o.length.into();
            m[r+24]=o.offset.into();
        }
        let r=row(parent);
        let flags=p.refusing_children.words();
        m[r+18]=n as u64;
        m[r+19]=base as u64;
        m[r+20]=flags.len() as u64;
        m[r+21]=p.refusing_children.count() as u64;
        tree_count(base).checked_add(tree_count(flags.len())).expect("tree flag storage exhausted");
        h.extend_from_slice(flags);
        let mut data=[0;11];
        let pending=k::la_tree_project_order(&mut m,&mut h,parent.index,child.index,child.generation,op,tree_count(target),self.unsupported_boxes(child)!=0,&mut data).unwrap();
        #[cfg(test)]
        { self.ordinal_writes+=m[9] as usize; }
        self.node_mut(parent).children=h[..m[r+18] as usize].iter().map(|&v|NodeKey{index:(v & 0xffff_ffff) as u32,generation:(v>>32) as u32}).collect();
        for i in 0..m[r+18] as usize {
            let key=self.children(parent)[i];
            let j=row(key);
            self.node_mut(key).ordinal=Ordinal{at:m[j+22].try_into().unwrap(),length:m[j+23].try_into().unwrap(),offset:m[j+24].try_into().unwrap()};
        }
        if pending {
            let mut action=admission::BitmapEdit(data);
            if let Some(walk)=undo {walk.bitmap=Some((parent,action))}
            else {assert!(self.advance_bitmap(parent,&mut action,&mut usize::MAX));}
        }
    }
}
