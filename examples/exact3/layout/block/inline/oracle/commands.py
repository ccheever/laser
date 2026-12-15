def add(s,sub):
    def edit(a,b):
        nonlocal s
        s=sub(s,a,b)
    s=s.replace("if let Some((n, at, style)) = self.text_cursor.take() {","""let which=packet(&[21,self.text_cursor.is_some() as u32,self.intrinsic_float.is_some() as u32,
        self.float.is_some() as u32,self.shrink.is_some() as u32,self.atomic.is_some() as u32]);
        if let Some((n, at, style)) = self.text_cursor.take(){trace(which,&[1]);""")
    for i,name in enumerate(["intrinsic_float","float","shrink","atomic"],2):
        edit(f"= self.{name}.take() {{",f"= self.{name}.take() {{trace(which,&[{i}]);")
    edit("let next = match self.next_node", "if which[5]==0{trace(which,&[0]);}let next=match self.next_node")
    edit("let n = ctx.tree.children(top.node).get(top.next).copied();", "let position=packet(&[22,top.next as u32,ctx.tree.children(top.node).len() as u32]);let n=ctx.tree.children(top.node).get(top.next).copied();")
    edit("top.next += 1;", "top.next+=1;trace(position,&[top.next as u32,n.is_some() as u32]);")
    edit("if style != 0 {","let keep=packet(&[22,0,0,0,0,self.plain_cacheable as u32,style as u32]);if style!=0{")
    edit("let (_, version, _) = ctx.tree.text_source(node);", "trace(keep,&[1,0,0,self.plain_cacheable as u32]);let (_,version,_)=ctx.tree.text_source(node);")
    edit("if self.styles.len() > 8 {", "trace(packet(&[23,0,0,0,self.styles.len() as u32,0,1,2]),&[0,0,0,(self.styles.len()>8) as u32]);if self.styles.len()>8{")
    edit("if let Some((key, slot)) = cache_key.zip(ctx.inline_cache) {","""let r=packet(&[17,0,0,0,0,0,0,0,0,0,0,p.itemization.boxes.len() as u32,
                p.shape_failure.is_some() as u32,ctx.provisional.is_some() as u32,p.styles.len() as u32,self.piece_indices.len() as u32]);
                let mut admission=[0,0x7fffffff,0,0,0,p.itemization.boxes.len().saturating_sub(self.piece_indices.len()) as u32];
                if let Some((key,slot))=cache_key.zip(ctx.inline_cache){""")
    edit("let evicted = slot.with_or_init(", "admission[4]=1;let evicted=slot.with_or_init(")
    edit("self.prepared = Some(p);\n            }\n        }\n        let p = self.prepared", "if cache_key.zip(ctx.inline_cache).is_some(){trace(r,&admission);}self.prepared=Some(p);}}let p=self.prepared")
    return s
