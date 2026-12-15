from pathlib import Path
here=Path(__file__).resolve().parent
def read(path):return (here/(path+".rs")).read_text()
def wrap(s,name,before,after,indent="    "):
    i=s.index("{",s.index("fn "+name+"("))+1
    j=s.index("\n"+indent+"}",i)
    return s[:i]+before+"let answer=(||{"+s[i:j]+"})();"+after+"answer"+s[j:]
def install(work,record,extra=False):
    p=work/"layout/block/src/line_output.rs"
    s=p.read_text()
    if not record:
        with (work/"layout/api/src/lines.rs").open("a") as f:
            f.write("""
impl LineIntern{
            pub fn lb_hashed(records:Vec<LineRecord>,value:u64)->Self{
                debug_assert_eq!(value,LinesHash::of(&records).finish());
                Self::with(records,value,None)
            }}
""")
        return adapter(p,s)
    with (work/"layout/api/src/lines.rs").open("a") as f:
        f.write("\nimpl LinesHash{pub fn lb_cursor(&self)->[u32;3]{[self.lines as u32,self.glyphs as u32,self.rest as u32]}}\n")
    def sub(a,b):
        nonlocal s
        assert s.count(a)==1,(a,s.count(a))
        s=s.replace(a,b)
    s=wrap(s,"new","let a=begin(f,&line,offset,inline_shift,placeholders);","started(a,&answer,f);")
    s=wrap(s,"static_position","let a=static_input(self,f,ctx,node,at);","trace(a,&[w(answer.0.x),w(answer.0.y),answer.1.direction as u32]);")
    sub("let metrics = shaper.metrics(style.font.font);","let metrics = shaper.metrics(style.font.font);let a=form(&[2,metrics.ascent.to_bits(),metrics.descent.to_bits()]);let answer=(||->Result<[U;2],UnitDiagnostic>{")
    sub("    ])\n}","    ])})();match answer{Ok(v)=>trace(a,&[0,w(v[0]),w(v[1])]),Err(_)=>trace(a,&[1])}answer\n}")
    sub("let [left, right] = self.inline_extent;","let [left, right] = self.inline_extent;trace(overflow_input(self,f),&[w(left),w(start),w(right-left),w(end-start),f.scroll_content().is_some() as u32]);")
    sub("let mut border = style.border;","let mut border = style.border;let mut row=piece_input(self,piece,extent,shift,padding,border);")
    sub("inline = inline + m.left;","atomic_source(&mut row,m,size);inline = inline + m.left;")
    sub("let index = indices.entry","piece_result(row,offset,size,padding,border,overflow);let index = indices.entry")
    sub("self.font_edges = Some((style, edges));","self.font_edges = Some((style, edges));let prior=self.block_extent;")
    sub("let shift = shifts.cell(prepared, cell);","let shift = shifts.cell(prepared, cell);let mut a=glyph_input(self,g.inline,g.baseline,edges,shift);a[10]=w(prior[0]);a[11]=w(prior[1]);")
    sub("        }\n\n        self.glyph = end;", """let g=record.glyphs.last().unwrap();
        trace(a,&[w(g.position.x),w(g.position.y),w(self.block_extent[0]),w(self.block_extent[1])]);}\n\n        self.glyph = end;""")
    sub("record.text_ranges.push(range);","trace(range_input(self,item.range.position,shift),&point_words(range.position));record.text_ranges.push(range);")
    sub("let i = *coordinate;","let mut a=part_input(*index,*coordinate,line,dy);let i=*coordinate;")
    sub("*y = *y + dy;","a[7]=w(*y);*y = *y + dy;let shifted=w(*y);")
    sub("*index += 1;\n        }\n        true","*index += 1;\n        }\n        trace(a,&[*index as u32,*coordinate as u32,shifted]);true")
    sub("pub fn cut_lines_with_baselines(", """pub fn cut_lines_with_baselines(lines:&[LineRecord],from:U,to:U,dy:U)->(Vec<LineRecord>,Baselines){
        cut_records(lines,from,to,dy);original_cut(lines,from,to,dy)
    }
    fn original_cut(""")
    sub("glyph.position.y = glyph.position.y + dy;", "let a=form(&[4,w(glyph.position.y),w(dy)]);glyph.position.y=glyph.position.y+dy;trace(a,&[w(glyph.position.y)]);")
    sub("range.position.y = range.position.y + dy;", "let a=form(&[4,w(range.position.y),w(dy)]);range.position.y=range.position.y+dy;trace(a,&[w(range.position.y)]);")
    sub("atomic.bounds.y = atomic.bounds.y + dy;", "let a=form(&[4,w(atomic.bounds.y),w(dy)]);atomic.bounds.y=atomic.bounds.y+dy;trace(a,&[w(atomic.bounds.y)]);")
    sub("self.hash.add_part(record, left)","added(&mut self.hash,record,left,true)")
    sub("self.hash.add_glyphs(last, &mut left);","added(&mut self.hash,last,&mut left,false);")
    sub("self.written();\n        match self.chunks.last_mut()", """self.written();
        let n=self.chunks.len();let last=self.chunks.last().map_or(0,Vec::len);let before=self.len();
        let a=form(&[11,n as u32,last as u32]);
        match self.chunks.last_mut()""")
    sub("    }\n    fn last_mut(&mut self) -> &mut LineRecord {","""        trace(a,&[if self.chunks.len()>n{self.chunks.last().unwrap().capacity() as u32}else{0},before as u32,PARTS as u32]);
    }
    fn last_mut(&mut self) -> &mut LineRecord {""")
    sub("let y = if i == 0 {","let mut route=0;let mut k=0;let y = if i == 0 {")
    sub("&mut line.glyphs[i - 1]", "route=1;k=i-1;&mut line.glyphs[i - 1]")
    sub("&mut line.text_ranges[i - line.glyphs.len() - 1]","route=2;k=i-line.glyphs.len()-1;&mut line.text_ranges[i - line.glyphs.len() - 1]")
    sub("&mut line.atomics[i - line.glyphs.len() - line.text_ranges.len() - 1]","route=3;k=i-line.glyphs.len()-line.text_ranges.len()-1;&mut line.atomics[i - line.glyphs.len() - line.text_ranges.len() - 1]")
    sub("as u32,shifted]);true","as u32,shifted,route,k as u32]);true")
    s=wrap(s,"advance","""let mut r=form(&[16,prepared.itemization.boxes.len() as u32,self.scanned as u32,self.by_box.len() as u32,self.relative as u32]);""",
        """if let Ok(done)=answer{
            if r[4]==0{r[5]=self.relative as u32;}
            trace(r,&[self.scanned as u32,self.relative as u32,self.by_box.len() as u32,done as u32,if r[5]==1{r[1]}else{0}]);
        }""")
    sub("shift = translate(shift, crate::flow::flow_relative(style.inset, basis, writing, calc)?);" if "crate::flow::flow_relative" in s else "shift = translate(shift, relative_offset(style.inset, basis, writing, calc)?);",
        """let delta=relative_offset(style.inset,basis,writing,calc)?;
        let r=form(&[17,w(shift.x),w(shift.y),w(delta.x),w(delta.y)]);
        shift=translate(shift,delta);trace(r,&point_words(shift));""")
    sub("let stop = end.min(start + 128);","let stop=end.min(start+128);trace(form(&[20,start as u32,end as u32]),&[stop as u32,(stop==end) as u32]);")
    sub("self.boxed |= cell.is_empty_inline();","""let atomic=flow.atomic(index);let level=prepared.bidi.level(index);
        let key=flow.style(index);let style=&prepared.styles[key];let context=prepared.itemization.context(index);
        let r=form(&[18,self.boxed as u32,cell.is_empty_inline() as u32,atomic.is_some() as u32,
            atomic.is_some_and(|a|fragments.contains_key(&a.node)) as u32,level.is_some() as u32,prepared.bidi.base as u32,
            level.unwrap_or(0) as u32,(style.vertical_align==VerticalAlign::Baseline) as u32,cell.is_tab() as u32,
            self.line.shifted_baselines as u32,box_edges.contains_key(&key) as u32,self.cell_extent_cache.is_some() as u32,
            self.cell_extent_cache.map_or(0,|c|c.0 as u32),key as u32,context.is_some() as u32]);
        let mut obs=[0;6];
        self.boxed |= cell.is_empty_inline();obs[0]=self.boxed as u32;""")
    sub("self.out_of_flow.insert(node, level | boxed);","self.out_of_flow.insert(node, level | boxed);obs[1]=1;obs[2]=self.out_of_flow[&node];")
    sub("if style.vertical_align != VerticalAlign::Baseline {","if style.vertical_align != VerticalAlign::Baseline {trace(r,&obs);")
    sub("if !tab && boxes.is_none() {","if !tab && boxes.is_none() {trace(r,&obs);")
    sub("previous == cell_style => extent,","previous == cell_style => {obs[3]=2;extent},")
    sub("let mut extent = font_extents(style, shaper)?;","obs[3]=1;obs[4]=boxes.is_some() as u32;let mut extent = font_extents(style, shaper)?;")
    sub("extent = [\n                            extent[0].min","let t=form(&[19,w(extent[0]),w(extent[1]),w(edges[0]),w(edges[1]),w(above),w(below)]);extent = [\n                            extent[0].min")
    sub("extent[1].max(edges[1] + below),\n                        ];","extent[1].max(edges[1] + below),];trace(t,&extent.map(w));")
    sub("(true, Some(b)) => {","(true, Some(b)) => {obs[5]=1;")
    sub("self.block_extent[0] = self.block_extent[0].min(baseline","trace(r,&obs);let t=form(&[27,w(self.block_extent[0]),w(self.block_extent[1]),w(baseline),w(extent[0]),w(extent[1])]);self.block_extent[0] = self.block_extent[0].min(baseline")
    sub("self.block_extent[1].max(baseline + extent[1]);","self.block_extent[1].max(baseline + extent[1]);trace(t,&self.block_extent.map(w));")
    sub("let end = (self.glyph + 128).min(line.glyphs.len());","""let mut step=[0;7];
        let initial=form(&[21,self.glyph as u32,line.glyphs.len() as u32,record.text_ranges.len() as u32,self.ranges.len() as u32,
            self.piece as u32,line.pieces.len() as u32,self.atomic as u32,line.atomics.len() as u32,self.placeholders as u32]);
        let end=(self.glyph+128).min(line.glyphs.len());step[0]=end as u32;step[1]=initial[3];""")
    sub("if end < line.glyphs.len() {","if end < line.glyphs.len() {trace(initial,&step);")
    sub("if end_range < self.ranges.len() {","step[1]=end_range as u32;if end_range < self.ranges.len() {trace(initial,&step);")
    sub("self.piece += 1;","self.piece+=1;step[2]=self.piece as u32;trace(initial,&step);")
    sub("record.inline_extent = self.inline_extent;","record.inline_extent = self.inline_extent;step[3]=1;step[4]=(!self.placeholders) as u32;")
    sub("self.atomic += 1;","self.atomic+=1;step[5]=self.atomic as u32;")
    sub("Ok(self.atomic == line.atomics.len())","step[6]=(self.atomic==line.atomics.len()) as u32;trace(initial,&step);Ok(self.atomic == line.atomics.len())")
    sub("let pos = translate(offset, point(a.inline, line.block + a.top));","""let pos = translate(offset, point(a.inline, line.block + a.top));
        let mut r=form(&[22,w(offset.x),w(offset.y),w(line.block),w(a.inline),w(a.top),
            fragments.contains_key(&a.node) as u32,ctx.tree.style(ctx.node).writing.mode as u32]);""")
    sub("let lm = logical::LogicalMargins::from_physical(parent_writing, m);","r[8..12].copy_from_slice(&side_words(m));let lm = logical::LogicalMargins::from_physical(parent_writing, m);")
    sub("at = translate(\n                        at,","r[12]=1;r[13..15].copy_from_slice(&point_words(shift));at = translate(\n                        at,")
    sub("f.place(ctx, id, at);","trace(r,&[w(pos.x),w(pos.y),1+r[12],w(at.x),w(at.y)]);f.place(ctx, id, at);")
    sub("let (static_position, static_writing)","trace(r,&point_words(pos));let (static_position, static_writing)")
    sub("let edges = match self.font_edges {","let reuse=form(&[24,self.font_edges.is_some() as u32,self.font_edges.map_or(0,|c|c.0 as u32),style as u32]);let edges = match self.font_edges {")
    sub("previous == style => edges,","previous == style => {trace(reuse,&[1]);edges},")
    sub("_ => font_extents(&prepared.styles[style], shaper)?,","_=>{trace(reuse,&[0]);font_extents(&prepared.styles[style], shaper)?},")
    sub("if a.size.width == Z && !fragments.contains_key(&a.node) {","let n=self.places.len();if a.size.width == Z && !fragments.contains_key(&a.node) {")
    sub("self.places.push(a.inline.raw());\n            }","self.places.push(a.inline.raw());\n            }trace(form(&[23,0,0,0,w(a.size.width),fragments.contains_key(&a.node) as u32]),&[0,0,(self.places.len()!=n) as u32]);")
    sub("let index = indices.entry(piece.node).or_default();","let index = indices.entry(piece.node).or_default();let update=form(&[25,w(self.inline_extent[0]),w(self.inline_extent[1]),w(size.width),w(size.height),self.line.hanging.is_some() as u32,w(offset.x),*index]);")
    sub("Ok((width == Z && height > Z && self.line.hanging.is_none()).then_some(offset.x))","""let value=(width == Z && height > Z && self.line.hanging.is_none()).then_some(offset.x);
        let mut e=self.inline_extent;if let Some(x)=value{e[0]=e[0].min(x);e[1]=e[1].max(x);}
        trace(update,&[w(e[0]),w(e[1]),*index]);Ok(value)""")
    s+=read("adapter/pack")+read("record")
    if extra:
        from boundaries import edges
        s+=edges(p.read_text())+read("extra").replace("fn line_transfers(){","fn line_transfers(){line_boundaries();")
    p.write_text(s)

def adapter(p,s):
    head=s[:s.index("impl Pending {")].replace("hash: LinesHash,","hash: [u32;7],")
    fields=s[s.index("pub(super) struct LineOutput"):s.index("impl Shifts {")]
    fields=fields.replace("out_of_flow: HashMap<NodeKey, u32>","out_of_flow: NodeTable")
    fields=fields.replace("by_node: HashMap<NodeKey, LayoutPoint>","by_node: NodeTable")
    p.write_text(head+read("adapter/pack")+read("adapter/pending")+fields+read("adapter/output")+s[s.index("#[cfg(test)]\nmod tests"):])
