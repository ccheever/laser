use super::*;
use core::ops::Range;
use tree_k::ffi as k;
#[cfg(test)]
const GROUP:usize=128;

#[derive(Clone,Copy,Default)]
pub(super) struct Ordinal {
    pub(super) at:u32,
    pub(super) length:u8,
    pub(super) offset:u8,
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
        let p=self.node(parent);
        let mut keys=p.children.clone();
        let n=tree_count(keys.len());
        let source=if op==0 {0} else {tree_count(self.child_index(child).unwrap())};
        if op==0 {keys.push(child)}
        let mut list=vec![0u64;keys.len()];
        let mut ord=vec![0u64;keys.len()];
        for (dst,&key) in ord.iter_mut().zip(&p.children) {
            let o=self.node(key).ordinal;
            *dst=(u64::from(o.length)<<32)|(u64::from(o.offset)<<40);
        }
        let mut stats=[0;2];
        let mut data=[0;11];
        let pending=k::la_tree_project_siblings(&mut ord,&mut list,p.refusing_children.words(),
            tree_count(p.refusing_children.count()),n,op,source,tree_count(target),
            self.unsupported_boxes(child)!=0,&mut data,&mut stats).unwrap();
        #[cfg(test)]
        { self.ordinal_writes+=usize::try_from(stats[1]).unwrap(); }
        let children=&mut self.node_mut(parent).children;
        children.clear();
        children.extend(list[..usize::try_from(stats[0]).unwrap()].iter().map(|&v|keys[usize::try_from(v).unwrap()]));
        for (&key,&word) in keys.iter().zip(&ord) {
            if word>>48==0 {continue}
            let length=((word>>32)&255) as u8;
            let position=(word&0xffff_ffff) as u32;
            let at=if length==0 {keys[position as usize].index} else {position};
            self.node_mut(key).ordinal=Ordinal{at,length,offset:((word>>40)&255) as u8};
        }
        if pending {
            let mut action=admission::BitmapEdit(data);
            if let Some(walk)=undo {walk.bitmap=Some((parent,action))}
            else {assert!(self.advance_bitmap(parent,&mut action,&mut usize::MAX));}
        }
    }
}
