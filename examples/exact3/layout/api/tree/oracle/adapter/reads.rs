struct KRead<'a> {
    n: &'a TreeNode,
    v: [u64;14],
    parent: bool,
}
impl<'a> KRead<'a> {
    fn style(&self)->&'a BoxStyle {
        match self.v[0] {
            0=>&self.n.style,
            _=>self.n.anonymous.get_or_init(||anonymous_style(&self.n.style)),
        }
    }
    fn deps(&self,t:&'a SimpleTree)->&'a SubtreeDeps {
        match self.v[0] {0=>&self.n.deps,_=>&t.anonymous_deps}
    }
    fn hints(&self)->SubtreeHints{
        SubtreeHints{unproven_natural_height:self.v[6],intrinsic_depends_on_block:self.v[7],node_flags:self.v[8].try_into().unwrap()}
    }
    fn text(&self)->&'a str {&self.n.text()[..self.v[10] as usize]}
    fn children(&self)->&'a [NodeKey] {&self.n.children[..self.v[1] as usize]}
}
impl SimpleTree {
    fn k_info(&self)->([u64;3],bool){
        let mut v=[0;3];
        let mutations=tree_k::la_tree_project_info(self.natural_gen,self.leaves.is_some(),
            tree_count(self.calc.expressions.len()),&mut v).unwrap();
        (v,mutations)
    }
    fn k_read(&self,k:NodeKey)->KRead<'_>{
        let n=self.node(k);
        let mut data=[0;80];
        data[8]=u64::from(self.leaves.is_some());
        let r=&mut data[24..];
        r[2]=u64::from(n.parent.is_some());
        r[3]=n.epoch.0;
        r[4]=n.style_epoch.0;
        r[8]=u64::from(tree_count(n.text().len()));
        r[9]=n.text.as_ref().map_or(0,|t|t.version.0);
        r[11]=n.paragraph_limit.map_or(0,|v|u64::from(v.get()));
        r[12]=u64::from(n.has_leaf);
        r[18]=u64::from(tree_count(n.children.len()));
        r[25]=u64::from(n.keyword_children.items);
        r[26]=u64::from(n.keyword_children.unread);
        r[27]=n.style.display as u64;
        r[28]=n.style.position as u64;
        r[29]=u64::from(n.style.flex_item_keywords.0);
        r[38]=n.hints.unproven_natural_height;
        r[39]=n.hints.intrinsic_depends_on_block;
        r[40]=u64::from(n.hints.node_flags);
        let mut v=[0;14];
        let parent=tree_k::la_tree_project_node(k.generation,&data,&mut v).unwrap();
        KRead{n,v,parent}
    }
}
