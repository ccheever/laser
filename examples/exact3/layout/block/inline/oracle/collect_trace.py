def install(s,sub,wrap):
    def edit(a,b):
        nonlocal s
        s=sub(s,a,b)
    s=wrap(s,"start","let row=init_row(f,text);","trace(row,&[w(answer.start.y),answer.run_index,f.inline_run_index,answer.minimum_items.is_some() as u32,answer.opener as u32,answer.inline_met as u32,answer.plain_cacheable as u32]);","")
    s=wrap(s,"intern_style","let row=style_row(self,&style,reusable);","trace(row,&[answer as u32,(self.styles.len()>row[1] as usize) as u32]);")
    edit("let end = s.floor_char_boundary","let row=text_row(s,at,self.source);let end=s.floor_char_boundary")
    edit("self.text_cursor = Some((n, end, style));\n            }","self.text_cursor=Some((n,end,style));}trace(row,&[end as u32,self.text_cursor.is_some() as u32,self.source as u32]);")
    edit("let lm = logical::LogicalMargins::from_physical(parent_writing, m);\n            if !logical","let row=shrink_row(parent_writing,child_style,m,intr,space.available[0]);let lm=logical::LogicalMargins::from_physical(parent_writing,m);\n            if !logical")
    edit("self.atomic = Some((n, style));\n            return Ok(Some(f.ask_box", """let fixed=space.fixed[0];
        let width=match space.available[0]{Available::Definite(w)=>(w-lm.inline_low-lm.inline_high).max(Z),_=>Z};
        trace(row,&[fixed.is_some() as u32,w(fixed.map_or(Z,|v|v.0)),w(width)]);
        self.atomic=Some((n,style));return Ok(Some(f.ask_box""")
    edit("let (w, h, base, min) =","let mut r=atomic_row(self,parent_writing,s,m);let (w, h, base, min) =")
    edit("let [width, height] = logical::logical_size(parent_writing, frag_size);","fragment_row(&mut r,frag_size,baselines);let [width,height]=logical::logical_size(parent_writing,frag_size);")
    edit("FrameAnswer::Intrinsic(s) => (s.max_content, Z, Z, s.min_content),","FrameAnswer::Intrinsic(s)=>{r[7]=s.min_content.raw() as u32;r[8]=s.max_content.raw() as u32;(s.max_content,Z,Z,s.min_content)},")
    edit("self.source += 1;","""self.source+=1;let outer=|v:U|(v+lm.inline_low+lm.inline_high).raw() as u32;
        trace(r,&[outer(w),outer(min),h.raw() as u32,base.raw() as u32,r[6],self.has_varying_atomic as u32,self.source as u32]);""")
    edit("self.plain_cacheable = false;\n            let s = ctx.tree.style(n);","""self.plain_cacheable=false;let s=ctx.tree.style(n);
        let mut decision=collect_row(s,f,ctx,n,self.source);let mut obs=[0;5];""")
    edit("if s.display == Display::None {","if s.display==Display::None{trace(decision,&[1]);")
    edit("if s.display == Display::Contents {","if s.display==Display::Contents{decision[10]=(!ctx.tree.text(n).is_empty()) as u32;trace(decision,&[2,decision[10]]);")
    edit("if ctx.tree.calc_table().get(id).fraction.is_infinite() {","decision[11]=1;if ctx.tree.calc_table().get(id).fraction.is_infinite(){decision[12]=1;trace(decision,&[12]);")
    edit("let at = CalcId(","obs[2]=1;let at=CalcId(")
    edit("if positioned(s) {\n                if !f.intrinsic()", "if positioned(s){obs[0]=if f.intrinsic(){4}else{3};trace(decision,&obs);if !f.intrinsic()")
    edit("self.intrinsic_float = Some((self.source, n));","obs[0]=5;trace(decision,&obs);self.intrinsic_float=Some((self.source,n));")
    edit("self.deferred.push_back((self.source, n));","obs[0]=6;trace(decision,&obs);self.deferred.push_back((self.source,n));")
    edit("self.float = Some(Child::new(f, ctx, n)?);","obs[0]=7;trace(decision,&obs);self.float=Some(Child::new(f,ctx,n)?);")
    edit("let style = self.intern_style(text_style, reusable);","obs[3]=reusable as u32;let style=self.intern_style(text_style,reusable);")
    edit("self.atomic = Some((n, style));\n                    return", "obs[0]=8;trace(decision,&obs);self.atomic=Some((n,style));return")
    edit("self.shrink = Some((n, style));","obs[0]=9;trace(decision,&obs);self.shrink=Some((n,style));")
    edit("self.atomic = Some((n, style));\n                let mut space","obs[0]=10;obs[4]=(parallel&&s.leaf_sizing.is_replaced()) as u32;trace(decision,&obs);self.atomic=Some((n,style));let mut space")
    edit("let start = |sides: LayoutSides|", "obs[0]=11;trace(decision,&obs);let box_input=box_row(self,s,p,m,Some(style));let start=|sides:LayoutSides|")
    edit("if edges != [Z; 2] {","""trace(box_input,&[w(start(p)),w(start(s.border)),w(start(m)),w(edges[0]),w(edges[1]),(edges!=[Z;2]) as u32,text as u32,(text!=style) as u32]);if edges!=[Z;2]{""")
    edit("self.bidi(ctx, top.node, style, false);","""let p=sides(s.padding,basis,calc)?;let m=sides(s.margin,basis,calc)?;
        trace(box_row(self,s,p,m,None),&[w(end(p)),w(end(s.border)),w(end(m))]);self.bidi(ctx,top.node,style,false);""")
    edit("if padding != LayoutSides::default()", "let mut row=cull_parent(s,padding,margin);if padding!=LayoutSides::default()")
    edit("|| s.position != Position::Static\n    {","|| s.position!=Position::Static{trace(row,&[]);")
    edit("let font = &ctx.tree.text_style(n).font;", "trace(row,&[1]);let font=&ctx.tree.text_style(n).font;")
    edit("let c = ctx.tree.style(child);","row=cull_child(ctx,n,child);let c=ctx.tree.style(child);")
    edit("if c.display != Display::Inline || ctx.tree.has_measured_leaf(child) {","if c.display!=Display::Inline||ctx.tree.has_measured_leaf(child){trace(row,&[1]);")
    edit("return Ok(false);\n        }\n    }\n    Ok(true)","trace(row,&[]);return Ok(false);}trace(row,&[1]);}\n    Ok(true)")
    return s
