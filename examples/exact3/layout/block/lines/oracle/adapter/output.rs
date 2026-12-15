#[derive(Default)]
struct NodeTable(Vec<u32>);
impl NodeTable{
    fn get(&self,k:&NodeKey)->Option<&u32>{
        let i=lb_native::lb_line_find(k.index,k.generation,&self.0).unwrap();
        (i!=0).then(||&self.0[i as usize])
    }
    fn store(&mut self,k:NodeKey,x:u32,y:u32){
        loop{
            match lb_native::lb_line_put(k.index,k.generation,x,y,&mut self.0).unwrap(){
                0=>return,
                u32::MAX=>panic!("node table too long"),
                n=>self.0.resize(n as usize,0),
            }
        }
    }
}
impl Shifts{
    pub fn advance(&mut self,f:&MeasuredBlockFrame,ctx:&StepContext<'_>,prepared:&Prepared)->Result<bool,UnitDiagnostic>{
        let boxes=&prepared.itemization.boxes;
        let mut r=form(&[16,boxes.len() as u32,self.scanned as u32,self.by_box.len() as u32,self.relative as u32]);
        let end=drive(r)[0] as usize;
        for b in &boxes[self.scanned..end]{
            r[5]|=(ctx.tree.style(b.node).position==Position::Relative) as u32;
            if r[5]!=0{break}
        }
        let d=drive(r);
        self.scanned=d[0] as usize;
        self.relative=d[1]!=0;
        self.by_box.reserve(d[4] as usize);
        for b in &boxes[self.by_box.len()..d[2] as usize]{
            let style=ctx.tree.style(b.node);
            let a=b.parent.map_or_else(LayoutPoint::default,|i|self.by_box[i]);
            let mut delta=LayoutPoint::default();
            if drive(form(&[26,0,0,(style.position==Position::Relative) as u32]))[1]!=0{
                delta=crate::flow::flow_relative(style.inset,f.child_percent_basis(),ctx.tree.style(ctx.node).writing,ctx.tree.calc_table())?;
            }
            let coords=drive(form(&[17,w(a.x),w(a.y),w(delta.x),w(delta.y)]));
            self.by_box.push(pt(&coords));
            self.by_node.store(b.node,coords[0],coords[1]);
        }
        Ok(d[3]!=0)
    }
    fn cell(&self,p:&Prepared,cell:usize)->LayoutPoint{
        let context=p.itemization.context(cell);
        if drive(form(&[26,context.is_some() as u32,self.by_box.len() as u32]))[0]!=0{
            self.by_box[context.unwrap()]
        }else{LayoutPoint::default()}
    }
    fn node(&self,k:NodeKey)->LayoutPoint{
        let i=lb_native::lb_line_find(k.index,k.generation,&self.by_node.0).unwrap();
        if i==0{LayoutPoint::default()}else{pt(&self.by_node.0[i as usize..])}
    }
}
fn font_extents(style:&TextStyle,shaper:&mut impl Shaper)->Result<[U;2],UnitDiagnostic>{
    let m=shaper.metrics(style.font.font);
    let d=drive(form(&[2,m.ascent.to_bits(),m.descent.to_bits()]));
    if d[0]!=0{return Err(UnitDiagnostic::NanInput)}
    Ok([u(d[1]),u(d[2])])
}
impl LineOutput{
    pub fn new(f:&mut MeasuredBlockFrame,mut line:Line,mut offset:LayoutPoint,inline_shift:U,placeholders:bool,direction:Direction)->Self{
        let d=drive(begin(f,&line,offset,inline_shift,placeholders));
        offset.x=u(d[0]);line.height=u(d[1]);line.baseline=u(d[2]);f.width=u(d[5]);
        f.cursor=LayoutSum::from_raw(((d[6] as u64)|((d[7] as u64)<<32)) as i64);
        f.adjoins=d[8]!=0;f.has_content=d[9]!=0;f.cleared_end_margin=d[10]!=0;
        if d[11]!=0{
            f.pending=MarginStrut::default();
            f.baseline(Some(line.baseline),Some(line.baseline),u(d[13]));
        }
        let ranges=core::mem::take(&mut line.text_ranges);
        f.lines.get_or_insert_with(||Box::<Pending>::default()).push(LineRecord{
            bytes:line.bytes.clone(),source:line.source.clone(),origin:pt(&d[12..]),height:line.height,
            baseline:line.baseline,used:line.used,forced:line.forced,
            selection_extension:line.selection_extension.as_ref().map(|(a,_)|a.clone()),
            glyphs:Vec::with_capacity(line.glyphs.len()),text_ranges:Vec::with_capacity(ranges.len()),
            atomics:Vec::with_capacity(line.atomics.len()),inline_extent:[Z;2]
        });
        Self{ranges,block_extent:[U::MAX,U::MIN],inline_extent:[u(d[3]),u(d[4])],font_edges:None,cells:[usize::MAX;2],
            cell_extent_cache:None,out_of_flow:NodeTable::default(),boxed:false,placeholders,direction,
            places_read:false,places:vec![],line,offset,glyph:0,atomic:0,piece:0}
    }
    fn publish_overflow(&self,f:&mut MeasuredBlockFrame,ctx:&StepContext<'_>){
        let d=drive(overflow_input(self,f));
        let r=layout_rect(&d);
        if d[4]==0{f.include_overflow(r,LayoutPoint::default());}
        else{
            let padding=LayoutSides{bottom:Z,..f.metrics.padding};
            f.scroll_content_mut().unwrap().include_flow(pt(&d),LayoutSize{width:r.width,height:r.height},
                LayoutSides::default(),padding,ctx.tree.style(ctx.node).writing.reversed_physical_axes());
        }
    }
    fn visit_cells(&mut self,p:&Prepared,box_edges:&HashMap<usize,Vec<(usize,[U;2])>>,fragments:&BTreeMap<NodeKey,FragmentId>,shaper:&mut impl Shaper)->Result<bool,UnitDiagnostic>{
        let flow=&p.flow;
        if self.cells[0]==usize::MAX{self.cells=[flow.index(self.line.bytes.start),flow.index(self.line.bytes.end)];}
        let d=drive(form(&[20,self.cells[0] as u32,self.cells[1] as u32]));
        for i in self.cells[0]..d[0] as usize{
            let cell=&flow.cells[i];let a=flow.atomic(i);let level=p.bidi.level(i);
            let key=flow.style(i);let style=&p.styles[key];let context=p.itemization.context(i);
            let boxes=box_edges.get(&key);
            let v=drive(form(&[18,self.boxed as u32,cell.is_empty_inline() as u32,a.is_some() as u32,
                a.is_some_and(|a|fragments.contains_key(&a.node)) as u32,level.is_some() as u32,p.bidi.base as u32,
                level.unwrap_or(0) as u32,(style.vertical_align==VerticalAlign::Baseline) as u32,
                cell.is_tab() as u32,self.line.shifted_baselines as u32,boxes.is_some() as u32,
                self.cell_extent_cache.is_some() as u32,self.cell_extent_cache.map_or(0,|c|c.0 as u32),key as u32,context.is_some() as u32]));
            self.boxed=v[0]!=0;
            if v[1]!=0{self.out_of_flow.store(a.unwrap().node,v[2],0);}
            let mut e=match v[3]{
                0=>continue,
                1=>font_extents(style,shaper)?,
                2=>self.cell_extent_cache.unwrap().1,
                _=>unreachable!()
            };
            if v[4]!=0{
                for &(font,[above,below]) in boxes.unwrap(){
                    let g=font_extents(&p.styles[font],shaper)?;
                    let t=drive(form(&[19,w(e[0]),w(e[1]),w(g[0]),w(g[1]),w(above),w(below)]));
                    e=[u(t[0]),u(t[1])];
                }
            }
            self.cell_extent_cache=Some((key,e));
            let mut b=self.line.baseline;
            if v[5]!=0{
                let node=p.itemization.boxes[context.unwrap()].node;
                for piece in &self.line.pieces{
                    if drive(form(&[24,0,0,0,(node==piece.node) as u32,piece.extent_of.is_some() as u32]))[1]!=0{
                        b=piece.baseline;break
                    }
                }
            }
            let t=drive(form(&[27,w(self.block_extent[0]),w(self.block_extent[1]),w(b),w(e[0]),w(e[1])]));
            self.block_extent=[u(t[0]),u(t[1])];
        }
        self.cells[0]=d[0] as usize;Ok(d[1]!=0)
    }
    pub fn step(&mut self,f:&mut MeasuredBlockFrame,ctx:&StepContext<'_>,fragments:&BTreeMap<NodeKey,FragmentId>,
        indices:&mut HashMap<NodeKey,u32>,p:&Prepared,box_edges:&HashMap<usize,Vec<(usize,[U;2])>>,
        shifts:&Shifts,shaper:&mut impl Shaper,_budget:&mut Budget)->Result<bool,UnitDiagnostic>{
        if !self.visit_cells(p,box_edges,fragments,shaper)?{return Ok(false)}
        #[cfg(all(test,debug_assertions))]
        if f.place_excess==Some(crate::place_seed::Excess::Reread){self.places_read=false;self.places.clear();}
        let l=&self.line;
        let places=drive(form(&[23,self.out_of_flow.0.first().copied().unwrap_or(0),self.places_read as u32,l.atomics.len() as u32]));
        if places[0]!=0{
            self.places_read=true;
            #[cfg(debug_assertions)]
            {f.place_reads+=places[1];}
            for a in &l.atomics{
                if drive(form(&[23,0,0,0,w(a.size.width),fragments.contains_key(&a.node) as u32]))[2]!=0{
                    self.places.push(a.inline.raw());
                }
            }
        }
        let record=f.lines.as_mut().unwrap().last_mut();
        let first=record.text_ranges.len();
        let d=drive(form(&[21,self.glyph as u32,l.glyphs.len() as u32,first as u32,self.ranges.len() as u32,
            self.piece as u32,l.pieces.len() as u32,self.atomic as u32,l.atomics.len() as u32,self.placeholders as u32]));
        for g in &l.glyphs[self.glyph..d[0] as usize]{
            let c=p.flow.index(g.glyph.cluster as usize);let key=p.flow.style(c);
            let reuse=drive(form(&[24,self.font_edges.is_some() as u32,self.font_edges.map_or(0,|c|c.0 as u32),key as u32]));
            let e=if reuse[0]!=0{self.font_edges.unwrap().1}else{font_extents(&p.styles[key],shaper)?};
            self.font_edges=Some((key,e));
            let v=drive(glyph_input(self,g.inline,g.baseline,e,shifts.cell(p,c)));
            self.block_extent=[u(v[2]),u(v[3])];
            record.glyphs.push(LineGlyph{glyph:g.glyph.clone(),face:g.font.0,source:g.source.clone(),position:pt(&v)});
        }
        self.glyph=d[0] as usize;
        for item in &self.ranges[first..d[1] as usize]{
            let mut r=item.range.clone();
            r.position=pt(&drive(range_input(self,r.position,shifts.cell(p,p.flow.index(item.byte)))));
            record.text_ranges.push(r);
        }
        if d[3]!=0{record.inline_extent=self.inline_extent;}
        if d[2]!=0{
            let piece=&l.pieces[self.piece];
            let extent=font_extents(&p.styles[piece.style],shaper)?;
            let from=piece.extent_of.unwrap_or(piece.node);
            let req=lb_native::lb_line_piece_request(piece.atomic.is_some(),piece.extent_of.is_some(),l.empty_inline_line,
                self.placeholders,piece.width.raw(),piece.inline.raw(),&self.places).unwrap();
            if req!=0{
                let style=ctx.tree.style(from);
                let calc=ctx.tree.calc_table();let basis=f.metrics.inner(0);
                let mut a=piece_input(self,piece,extent,shifts.node(from),sides(style.padding,basis,calc)?,style.border);
                if req==2{
                    if let Some(&id)=fragments.get(&from){
                        atomic_source(&mut a,sides(style.margin,basis,calc)?,ctx.arena.with(id,|f|f.size));
                    }
                }
                let v=drive(a);
                let index=indices.entry(piece.node).or_default();
                let t=drive(form(&[25,w(self.inline_extent[0]),w(self.inline_extent[1]),v[2],v[3],l.hanging.is_some() as u32,v[0],*index]));
                let id=ctx.arena.insert(Fragment{node:piece.node,index:*index,key:(ctx.key.unwrap().0,ctx.tree.epoch(piece.node)),
                    size:LayoutSize{width:u(v[2]),height:u(v[3])},padding:edges(&v[4..]),border:edges(&v[8..]),
                    overflow:layout_rect(&v[12..]),..Fragment::default()});
                *index=t[2];f.extras().refs.push(id);f.place(ctx,id,pt(&v));
                self.inline_extent=[u(t[0]),u(t[1])];
            }
            self.piece=d[2] as usize;
            #[cfg(debug_assertions)]
            {_budget.layout_work.inline_pieces+=1;}
        }
        if d[4]!=0{self.publish_overflow(f,ctx);}
        if d[5]!=0{
            let a=&l.atomics[self.atomic];let id=fragments.get(&a.node);
            let parent=ctx.tree.style(ctx.node).writing;
            let style=ctx.tree.style(a.node);
            let mut row=form(&[22,w(self.offset.x),w(self.offset.y),w(l.block),w(a.inline),w(a.top),
                id.is_some() as u32,parent.mode as u32]);
            row[12]=(style.position==Position::Relative) as u32;
            let v=drive(row);
            f.lines.as_mut().unwrap().last_mut().atomics.push(LineAtomic{node:a.node,source:a.source.clone(),
                bounds:LayoutRect{x:u(v[0]),y:u(v[1]),width:a.size.width,height:a.size.height}});
            if v[2]!=0{
                let calc=ctx.tree.calc_table();
                row[8..12].copy_from_slice(&side_words(sides(style.margin,f.metrics.inner(0),calc)?));
                if v[2]==2{row[13..15].copy_from_slice(&point_words(crate::flow::flow_relative(style.inset,f.child_percent_basis(),parent,calc)?));}
                f.place(ctx,*id.unwrap(),pt(&drive(row)[3..]));
            }else{
                let at=drive(static_input(self,f,ctx,a.node,pt(&v)));
                let writing=Writing{direction:if at[2]==0{Direction::Ltr}else{Direction::Rtl},..parent};
                let rect=f.place_alignment(ctx,a.node).ok().flatten();
                f.extras().pending_oof.push_back(OutOfFlow{node:a.node,static_position:pt(&at),static_writing:writing,
                    containing_block:None,static_rect:rect});
            }
            self.atomic=d[5] as usize;
        }
        Ok(d[6]!=0)
    }
}
pub fn line_boxes(lines:&[LineRecord])->Vec<(U,U)>{
    lines.iter().map(|l|{let v=drive(cut_input(l,Z,Z,Z));(u(v[2]),u(v[3]))}).collect()
}
pub fn line_inline_extents(lines:&[LineRecord])->Vec<(U,U)>{
    lines.iter().map(|l|{let v=drive(cut_input(l,Z,Z,Z));(u(v[0]),u(v[1]))}).collect()
}
pub fn cut_lines(lines:&[LineRecord],from:U,to:U,dy:U)->Vec<LineRecord>{
    cut_lines_with_baselines(lines,from,to,dy).0
}
pub fn cut_lines_with_baselines(lines:&[LineRecord],from:U,to:U,dy:U)->(Vec<LineRecord>,Baselines){
    let mut result=vec![];let mut b=Baselines::default();
    for l in lines{
        let d=drive(cut_input(l,from,to,dy));
        if d[4]==0{continue}
        let mut line=l.clone();line.origin.y=u(d[5]);
        let shifted=|y:U|u(drive(form(&[4,w(y),w(dy)]))[0]);
        for g in &mut line.glyphs{g.position.y=shifted(g.position.y);}
        for t in &mut line.text_ranges{t.position.y=shifted(t.position.y);}
        for a in &mut line.atomics{a.bounds.y=shifted(a.bounds.y);}
        let pair=drive(form(&[29,b.first.is_some() as u32,w(b.first.unwrap_or(Z)),d[6]]));
        b.first=Some(u(pair[0]));b.last=Some(u(pair[1]));result.push(line);
    }
    (result,b)
}
