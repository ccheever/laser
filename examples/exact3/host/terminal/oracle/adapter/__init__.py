"""Replace only the selected bodies in a scratch copy. Never rewrite tests."""
from pathlib import Path
import re

def adapt(crate, work):
    src = crate/"src"
    def swap(name, old, new):
        path = src/(name+".rs")
        text = path.read_text()
        assert text.count(old)==1, old
        path.write_text(text.replace(old,new))

    def body(name, signature, replacement, indent=4):
        path = src/(name+".rs")
        text = path.read_text()
        assert text.count(signature)==1, signature
        start = text.index("{",text.index(signature))+1
        end = text.index("\n"+" "*indent+"}",start)
        path.write_text(text[:start]+"\n"+replacement+"\n"+text[end:])

    # These are compile-time constants in the Rust API as well.
    for name in ("COLUMN","ROW"):
        value=re.search(r"const TERM_"+name+r": f32=([0-9.]+)",Path("lib.lsrk").read_text())[1]
        path=src/"lib.rs"
        updated,n=re.subn(r"pub const "+name+r": f32 = [0-9.]+;",f"pub const {name}: f32 = {value};",path.read_text())
        assert n==1
        path.write_text(updated)
    with (src/"lib.rs").open("a") as f:
        f.write('\n#[allow(unused_imports)] mod k { include!(env!("TERM_BINDINGS")); }\n')
    build = crate/"build.rs"
    build.write_text(build.read_text().replace("fn main() {",'''fn main() {
    println!("cargo:rerun-if-env-changed=TERM_LIB");
    println!("cargo:rustc-link-search=native={}", std::env::var("TERM_LIB").unwrap());
    println!("cargo:rustc-link-lib=static=terminal");'''))
    body("raster","pub fn sextant_char(", """
        char::from_u32(crate::k::term_raster_sextant_char(mask.into()).unwrap()).unwrap()
    """,0)
    body("color","fn from_env(", """
        match crate::k::term_color_color_depth_detect(no_color, term.as_bytes(), colorterm.as_bytes()).unwrap() {
            0=>Self::Monochrome,4=>Self::Ansi16,8=>Self::Ansi256,24=>Self::TrueColor,_=>unreachable!()
        }""")
    body("color","fn reduce(", """
        let value=crate::k::term_color_reduce(self as u32,u32::from_be_bytes([0,rgb.0,rgb.1,rgb.2])).unwrap();
        let [none,r,g,b]=value.to_be_bytes();
        (none==0).then_some(Rgb(r,g,b))""")
    body("color","fn write(", """
        let mut buf=[0;17];
        let n=crate::k::term_color_write(self as u32,u32::from_be_bytes([0,rgb.0,rgb.1,rgb.2]),background,&mut buf).unwrap();
        out.push_str(std::str::from_utf8(&buf[..n as usize]).unwrap());""")
    body("color","fn push_u8(", """
        let mut buf=[0;3];
        let n=crate::k::term_color_digit(value.into(),&mut buf).unwrap();
        out.push_str(std::str::from_utf8(&buf[..n as usize]).unwrap());""",0)
    body("grid","pub fn contains(", """
        if crate::k::term_grid_cell_rect_overflows(self.x,self.y,self.w,self.h,x,y).unwrap() {
            {let _=std::hint::black_box(i32::MAX)+1;};
        }
        crate::k::term_grid_cell_rect_contains(self.x,self.y,self.w,self.h,x,y).unwrap()""")
    body("grid","pub fn intersect(", """
        {
            match crate::k::term_grid_intersect_fault(self.x,self.y,self.w,self.h,o.x,o.y,o.w,o.h).unwrap() {
                0=>{}, 1=>{let _=std::hint::black_box(i32::MAX)+1;},
                2=>{let _=std::hint::black_box(i32::MIN)-1;}, _=>unreachable!()
            }
        }
        let x=crate::k::term_grid_intersect_axis(self.x,self.w,o.x,o.w).unwrap();
        let y=crate::k::term_grid_intersect_axis(self.y,self.h,o.y,o.h).unwrap();
        CellRect{x:(x>>32) as i32,y:(y>>32) as i32,w:x as i32,h:y as i32}""")
    swap("grid","    cells: Vec<Cell>,","    cells: Vec<Cell>,\n    continuation: Vec<u8>,")
    swap("grid","            links: Vec::new(),","            continuation: vec![0;cols*rows],\n            links: Vec::new(),")
    swap("grid","links: Vec<String>,","links: Vec<u32>, link_bytes: Vec<u8>,")
    swap("grid","links: Vec::new(),","links: Vec::new(), link_bytes: Vec::new(),")
    body("grid","pub fn link(", """
        let size=self.link_bytes.len();
        self.link_bytes.resize(size+url.len(),0);
        self.links.push(0);
        let id=crate::k::term_grid_save_link(url.as_bytes(),&mut self.link_bytes,&mut self.links).unwrap();
        if id>>32!=1 {
            self.links.pop();
            self.link_bytes.truncate(size);
        }
        if id==u64::MAX-1 {return std::hint::black_box(u16::MAX)+1;}
        u16::try_from(id & 0xffff_ffff).unwrap()""")
    body("grid","fn url(", "        self.url_at(link.into())")
    swap("grid","src.links.iter().map(|url| self.link(url))",
         "(1..=src.links.len()).map(|id| self.link(src.url_at(id.try_into().unwrap()).unwrap()))")
    swap("grid","start: usize, end: usize) {","start: usize, end: usize, wide:bool,empty:bool) {")
    body("grid","fn clear_split_wide(", """
        let base=row*self.cols;
        let span=crate::k::term_grid_assign(&mut self.continuation[base..base+self.cols],u32::try_from(start).unwrap(),u32::try_from(end).unwrap(),wide,empty).unwrap();
        assert_ne!(span,u64::MAX);
        for x in ((span>>32) as usize..start).chain(end..span as u32 as usize) {
            self.cells[base+x].text=" ".into();
        }""")
    swap("grid","self.clear_split_wide(y, x0, x1);","self.clear_split_wide(y,x0,x1,false,false);")
    swap("grid","self.clear_split_wide(row, x0, x0 + cols);","self.clear_split_wide(row,x0,x0+cols,true,text.is_empty());")
    body("paint","pub fn snap_rect(", """
        let mut dims=[0;4];
        assert!(crate::k::term_paint_snap_rect(x,y,w,h,&mut dims).unwrap());
        let [x,y,w,h]=dims;
        CellRect{x,y,w,h}""",0)
    path=src/"measure.rs"
    path.write_text(path.read_text().replace("use unicode_segmentation::UnicodeSegmentation;\n","")
                    .replace("use unicode_width::UnicodeWidthStr;\n",""))
    body("measure","pub fn columns(", """
        crate::k::term_measure_columns(px).unwrap() as usize""",0)
    with (src/"pointer.rs").open("a") as f:
        f.write("""
fn plane(rects: impl Iterator<Item=CellRect>) -> Vec<i32> {
    rects.flat_map(|r|[r.x,r.y,r.w,r.h]).collect()
}
""")
    body("pointer","pub fn hit_test(", """
        let layer=plane(painted.layer.into_iter());
        let runs=plane(painted.runs.iter().map(|t|t.1));
        let hits=plane(painted.hits.iter().map(|t|t.1));
        if crate::k::term_pointer_overflows(&layer,&runs,&hits,col,row).unwrap() {
            {let _=std::hint::black_box(i32::MAX)+1;};
        }
        let index=crate::k::term_pointer_hit_test(&layer,&runs,&hits,col,row).unwrap();
        match index {
            0=>Hit::None,
            0x80000000=>Hit::OutsideLayer,
            0x40000001..=0x7fffffff=>{
                let (node,_,href)=&painted.runs[(index-0x40000001) as usize];
                Hit::Run{node:*node,href:href.clone()}
            }
            _=>Hit::Node(painted.hits[(index-1) as usize].0)
        }""",0)
    body("pointer","pub fn scroller_at(", """
        let layer=plane(painted.layer.into_iter());
        let scroll=plane(painted.scrollers.iter().map(|t|t.1));
        if crate::k::term_pointer_overflows(&layer,&[],&scroll,col,row).unwrap() {
            {let _=std::hint::black_box(i32::MAX)+1;};
        }
        let index=crate::k::term_pointer_scroller_at(&layer,&scroll,col,row).unwrap();
        index.checked_sub(1).map(|i|painted.scrollers[i as usize])""",0)
    body("pointer","pub fn primary_scroller(", """
        let index=crate::k::term_pointer_primary_scroller(painted.scrollers.len().try_into().unwrap()).unwrap();
        index.checked_sub(1).map(|i|painted.scrollers[i as usize])""",0)
    with (src/"lib.rs").open("a") as f:
        f.write("\n"+Path("oracle/adapter/ids.rs").read_text())
    swap("surface","Mutex<HashMap<String, SurfaceSlot>>","Mutex<Slots>")
    swap("surface","""    geometry: SurfaceGeometry,
    node_id: Option<u32>,
    submitted_gen: u64,
    presented_gen: u64,
    last_flush_ms: u32,""","    state: [u64; 9],")
    swap("surface","""let existed = slots.contains_key(id);
        let geom = slots.entry(id.to_string()).or_default().geometry;""",
         "let (slot,existed)=slot_entry(&mut slots,id); let geom=slot.geometry();")
    swap("surface","slots.get(id).map(|s| s.geometry)", "slot_index(&slots,id).map(|i|slots[i].1.geometry())")
    swap("surface","slots.keys().cloned()", "slots.iter().map(|(id,_)|id.clone())")
    swap("surface","slots.get(id).and_then(|s| s.frame.clone())","slot_index(&slots,id).and_then(|i|slots[i].1.frame.clone())")
    with (src/"surface.rs").open("a") as f:
        f.write(Path("oracle/adapter/surface.rs").read_text())
    body("surface","pub fn present(", """
        let mut slots=self.slots.lock().unwrap();
        let (slot,_)=slot_entry(&mut slots,id);
        let (status,delta)=slot.transition(3,0,expected_mount_gen.unwrap_or(0),0,expected_mount_gen.is_some());
        if delta!=0 {slot.frame=Some(Arc::new(frame));}
        let ack=slot.ack(status);
        drop(slots);
        if delta!=0 {self.generation.fetch_add(delta,Ordering::AcqRel);}
        ack""")
    body("surface","pub fn clear(", """
        let mut slots=self.slots.lock().unwrap();
        if let Some(i)=slot_index(&slots,id) {\n            let slot=&mut slots[i].1;
            let (_,delta)=slot.transition(4,0,0,0,false);
            drop(slots);
            if delta!=0 {self.generation.fetch_add(delta,Ordering::AcqRel);}
        }""")
    body("surface","pub fn mark_presented(", """
        let mut slots=self.slots.lock().unwrap();
        let mut acks=Vec::new();
        for (id,slot) in slots.iter_mut() {
            let (status,_)=slot.transition(5,0,flush_ms.into(),0,false);
            if status==1 {acks.push((id.clone(),slot.ack(status)));}
        }
        acks""")
    for op,method in enumerate(["sync_layout","rebind_after_reload"]):
        body("surface","pub fn "+method+"(", """
        let mut slots=self.slots.lock().unwrap();
        let indices=crate::term_indices(mounted.iter().map(|m|m.0.as_str()),slots.iter().map(|row|row.0.as_str()));
        let mut changed=Vec::new();
        for ((id,slot),index) in slots.iter_mut().zip(indices) {
            let (status,_)=match index.checked_sub(1) {
                Some(i)=>{let (_,n,w,h)=mounted[i as usize]; slot.transition(OP,n,w as u64,h as u64,false)},
                None=>slot.transition(2,0,0,0,false)
            };
            if status==1 {changed.push((id.clone(),slot.geometry()));}
        }
        changed""".replace("OP",str(op)))
    path=src/"surface.rs"
    for typ,fn,variants in [
        ("PixelFormat","pixel_format","Rgb24 Rgba32"),
        ("ScaleFit","scale_fit","Contain Cover Stretch"),
        ("RasterMode","raster_mode","Sextant HalfBlock Quadrant Braille Ascii Shape Mosaic")]:
        text=path.read_text()
        start=text.index("{",text.index("pub fn parse(",text.index("impl "+typ+" {")))+1
        end=text.index("\n    }",start)
        arms="".join(f"{i}=>Some(Self::{v})," for i,v in enumerate(variants.split(),1))
        path.write_text(text[:start]+"\n        match crate::k::term_surface_"+fn+"_parse(s.as_bytes()).unwrap(){"+arms+"_=>None}"+text[end:])
    for name,first,params in [("pixel","(width as usize)","width.into(),height.into(),u32::try_from(format.stride()).unwrap()"),("cell","cols","cols as u64,rows as u64,u32::try_from(CELL_STRIDE).unwrap()")]:
        text=path.read_text()
        start=text.index("let needed = "+first)
        end=text.index("Ok(Self",start)
        path.write_text(text[:start]+f"""let mut size=[0];
        let status=crate::k::term_surface_frame({params},data.len() as u64,&mut size).unwrap();
        if status!=0 {{
            let mut dst=[0;192];
            let n=crate::k::term_surface_error({params},data.len() as u64,size[0],status,&mut dst).unwrap();
            return Err(std::str::from_utf8(&dst[..n as usize]).unwrap().into());
        }}
        """+text[end:])
    body("image","pub fn at(", """
        let [_,r,g,b]=crate::k::term_image_decoded_at(&self.rgba,self.width,self.height,x,y).unwrap().to_be_bytes();
        Rgb(r,g,b)""")
    body("image","pub fn half_blocks(", """
        let mut buf=vec![0;2*cols*rows];
        assert!(crate::k::term_image_half_blocks(&self.rgba,self.width,self.height,cols.try_into().unwrap(),rows.try_into().unwrap(),&mut buf).unwrap());
        let unpack=|p:u32| {let [_,r,g,b]=p.to_be_bytes(); Rgb(r,g,b)};
        let mut pixels=buf.chunks_exact(2);
        (0..rows).map(|_|pixels.by_ref().take(cols).map(|p|(unpack(p[0]),unpack(p[1]))).collect()).collect()""")
    body("image","fn admitted_header(", """
        let value=crate::k::term_image_header(png).unwrap();
        (value!=0).then_some(((value>>32) as u32,value as u32))""",0)
    body("image","fn within_pixels(", """
        crate::k::term_image_within_pixels(width,height).unwrap()""",0)
    body("image","fn read_png(", """
        use std::io::Read as _;
        let head=crate::k::term_image_read(len,0,&[],false).unwrap();
        if head==0 {return None;}
        let mut png=vec![0;head as usize];
        file.read_exact(&mut png).ok()?;
        let amount=crate::k::term_image_read(len,head,&png,false).unwrap();
        if amount==0 {return None;}
        file.take(amount.into()).read_to_end(&mut png).ok()?;
        (crate::k::term_image_read(len,u32::try_from(png.len()).unwrap(),&png,true).unwrap()==u32::MAX).then_some(png)""",0)
    body("image","fn evict(", """
        let mut data=Vec::new();
        let mut rows=Vec::new();
        let mut names=Vec::new();
        let mut keys=Vec::new();
        for (key,entry) in &self.by_path {
            keys.push(crate::term_key(&mut data,key));
            names.push(key.clone());
            rows.extend([entry.bytes as u64,entry.last_used,2*entry.decoded.is_some() as u64]);
        }
        let visible:Vec<_>=self.by_node.values().map(|s|crate::term_key(&mut data,s)).collect();
        let mut charge=[self.cached_bytes as u64];
        let mut slots=vec![0;4*visible.len()+2*keys.len()];
        let mut remove=vec![0;keys.len()];
        let visits=crate::k::term_image_cache(&data,&keys,&visible,&mut rows,&mut charge,self.byte_limit as u64,
            u32::try_from(self.entry_limit).unwrap_or(u32::MAX),prune_failed,&mut slots,&mut vec![0;keys.len()],&mut remove).unwrap();
        assert_ne!(visits,u32::MAX);
        #[cfg(test)]
        {self.visited+=visits as usize;}
        self.cached_bytes=charge[0] as usize;
        for (key,flag) in names.iter().zip(remove) {
            if flag!=0 {self.by_path.remove(key);}
        }""")
    path=src/"keys.rs"
    text=path.read_text()
    path.write_text(text[:text.index("/// Incremental VTE")]+Path("oracle/adapter/keys.rs").read_text()+text[text.index("#[cfg(test)]"):])
    body("keys","pub fn parse(", """
        project(crate::k::term_keys_key_parse(spec.as_bytes()).unwrap(),spec)""")
    body("keys","pub fn chord(", """
        let (v,text)=match self {
            Key::Char(c)=>(0x1000000|*c as u32,""),
            Key::Ctrl(c)=>(0x2000000|*c as u32,""),
            Key::BackTab=>(18,""),
            Key::Named(s)=>(0,*s),
            Key::Chord(s)=>(0,s.as_str())
        };
        let mut buf=vec![0;text.len()+16];
        let n=crate::k::term_keys_key_chord(v,text.as_bytes(),&mut buf).unwrap();
        buf.truncate(n as usize);
        String::from_utf8(buf).unwrap()""")
    path=src/"input.rs"
    text=path.read_text()
    path.write_text(text[:text.index("let clean: String")]+"""let mut bytes=vec![0;pasted.len()];
            let n=crate::k::term_input_paste(pasted.as_bytes(),multiline,&mut bytes).unwrap();
            let clean=std::str::from_utf8(&bytes[..n as usize]).unwrap();
            """+text[text.index("self.edit_field(node, self.caret.."):])
    body("input","fn move_focus(", """
        let ids=self.focusable_order();
        let allowed:Vec<_>=ids.iter().map(|n|u8::from(self.allows_traversal(*n))).collect();
        let result=crate::k::term_input_focus(&ids,&allowed,self.focus.is_some(),self.focus.unwrap_or(0),back).unwrap();
        if result!=0 {
            let node=ids[(result-1) as usize];
            self.focus=Some(node);
            self.sync_caret_to_end(node);
            self.scroll_node_into_view(node,"nearest");
            self.generation=self.generation.wrapping_add(1);
        }""")
    def section(name,start,end,new):
        path=src/(name+".rs")
        text=path.read_text()
        a=text.index(start)
        b=text.index(end,a)
        path.write_text(text[:a]+new+text[b:])

    section("grid","    /// Switch the open hyperlink","    /// Fade everything","""
    fn url_at(&self,id:u32) -> Option<&str> {
        let span=crate::k::term_grid_url(&self.link_bytes,&self.links,id).unwrap();
        (span!=0).then(||std::str::from_utf8(&self.link_bytes[(span>>32) as usize..span as u32 as usize]).unwrap())
    }

""")
    section("grid","if copy_cols > 0 {","\n        }\n    }\n\n    fn clear_split_wide","""
            let base=row*self.cols;
            let action=crate::k::term_grid_blit(&src.continuation[y*src.cols..(y+1)*src.cols],
                &mut self.continuation[base..base+self.cols]).unwrap();
            match action {
                1=>self.cells[base+copy_cols-1].text=" ".into(),
                2=>self.cells[base+copy_cols].text=" ".into(),
                _=>()
            }""")
    swap("input","use crate::paint::FieldLayout;","")
    section("input","let len = text.graphemes(true).count();","if self.caret != next {","""
                let field=self.presented.as_ref().and_then(|p|p.fields.iter().find(|f|f.node==node));
                let secure=self.companion.nodes.get(&node).is_some_and(|m|m.secure);
                let result=crate::k::term_input_move(text.as_bytes(),name.as_bytes(),pos as u64,
                    multiline,secure,field.is_some(),field.map_or(0,|f|f.width as u32),
                    &mut vec![0;text.len()],&mut vec![0;2*(text.len()+1)]).unwrap();
                let next=match result>>32 {
                    0=>result as usize,
                    1=>return Ok(None),
                    2=>return Ok(Some(After::Continue)),
                    _=>unreachable!()
                };
                """)
    section("input","let mut value = self.current_field_text(node);","self.field_text.insert(node, value.clone());","""
        let text=self.current_field_text(node);
        let mut dst=vec![0;text.len()+replacement.len()];
        let mut ends=vec![0;dst.len()];
        let result=crate::k::term_input_edit(text.as_bytes(),replacement.as_bytes(),range.start as u64,range.end as u64,&mut ends,&mut dst).unwrap();
        if result==u64::MAX-1 {return Ok(());}
        assert_ne!(result,u64::MAX);
        self.caret=(result>>32) as usize;
        dst.truncate(result as u32 as usize);
        let value=String::from_utf8(dst).unwrap();
        """)
    swap("input","sc.split_ascii_whitespace().any(|tok| tok == chord)","crate::k::term_input_shortcut(sc.as_bytes(),chord.as_bytes()).unwrap()")
    swap("host","shown_at_frame: HashMap<u32, u64>","shown_at_frame: Vec<crate::k::TermShown>")
    swap("host","shown_at_frame: HashMap::new()","shown_at_frame: Vec::new()")
    section("host","let shown_set:", "self.presented = Some(painted);","""
        let mut next=vec![crate::k::TermShown::default();2*painted.shown.len()];
        assert!(crate::k::term_host_publish(&self.shown_at_frame,frame_no,&painted.shown,&[],&mut next).unwrap());
        self.shown_at_frame=next;
        """)
    body("host","pub fn is_armed(", """
        crate::k::term_host_armed(&self.shown_at_frame,node).unwrap()!=0""")
    swap("reload",".filter_map(|(&nid, &frame)| {",""".filter(|row|row.used!=0).filter_map(|row| {
                let (nid,frame)=(row.node,row.frame);""")
    section("reload","self.shown_at_frame.clear();","self.focus = focus_key","""
        let (nodes,ages):(Vec<_>,Vec<_>)=prev_armed.into_iter().filter_map(|(key,age)|
            key.resolve(&self.snapshot,&self.companion).map(|node|(node,age))).unzip();
        self.shown_at_frame.resize(2*nodes.len(),crate::k::TermShown::default());
        assert!(crate::k::term_host_publish(&[],0,&nodes,&ages,&mut self.shown_at_frame).unwrap());
        """)
    section("host","let max_off = (content_h - ph).max(0.0);\n                    let desired = match block", "if (next - cur)", """
                    let next=crate::k::term_host_scroll(rel_y,th,ph,cur,content_h,block.as_bytes()).unwrap();
                    """)
    section("reload","if cols == 0 || max_rows", "let clip = grid.bounds();","""
    let mut colors=[0;2];
    let rows=crate::k::term_reload_overlay(cols.try_into().unwrap(),tone as u32,
        details.len().try_into().unwrap(),u32::try_from(max_rows).unwrap_or(u32::MAX),!headline.is_empty(),&mut colors).unwrap();
    if rows==0 {return None;}
    let total_rows=rows as usize;
    let detail_count=total_rows-1;
    let mut grid=Grid::new(cols,total_rows);
    let [bg,fg]=colors.map(|c|{let [_,r,g,b]=c.to_be_bytes();Rgb(r,g,b)});
    """)
    body("reload","fn resolve(", """
        let order:Vec<_>=snapshot.all_reading_order().into_iter().collect();
        let mut data=Vec::new();
        let mut key=|s:Option<&str>|s.map_or(crate::k::TermKey{at:0,size:u32::MAX},|s|crate::term_key(&mut data,s));
        let mut keys=vec![key(self.id.as_deref()),key(self.test_id.as_deref())];
        for node in &order {
            let meta=companion.nodes.get(node);
            keys.push(key(meta.and_then(|m|m.id.as_deref())));
            keys.push(key(meta.and_then(|m|m.test_id.as_deref())));
        }
        crate::k::term_reload_keys(&data,&keys).unwrap().checked_sub(1).map(|i|order[i as usize])""")
    with (src/"inline.rs").open("a") as f:
        f.write(Path("oracle/adapter/history.rs").read_text())
    swap("inline","printed: HashSet<PrintedKey>,\n    printed_order: VecDeque<PrintedKey>,","printed: History,")
    swap("inline","printed: HashSet::new(),\n            printed_order: VecDeque::new(),","printed: History::default(),")
    swap("inline","queries: VecDeque<usize>","queries: [u32;MAX_PENDING_QUERIES+1]")
    swap("inline","queries: VecDeque::new()","queries: [0;MAX_PENDING_QUERIES+1]")
    body("inline","pub fn unanswered(", "        self.queries[0] as usize")
    body("inline","pub fn answered<", """
        let reply=crate::k::term_inline_pending(&mut self.queries,false,row as u32).unwrap();
        if reply&0x200000000!=0 { let _=std::hint::black_box(i32::MIN)-1; }
        if reply&0x100000000!=0 { host.set_anchor(reply as i32); }""")
    body("inline","fn record_printed(", "        self.printed.step(1,&key);")
    section("inline","self.printed\n            .retain(", "self.log = host.log_node();",
            "self.printed.step(2,&PrintedKey::Node(0));\n        ")
    path=src/"inline.rs"
    path.write_text(path.read_text().replace("self.printed_order.clear();",""))
    section("inline","let settled = children","let bottom_of", """
        let flags:Vec<_>=children.iter().map(|c|c.busy as u8+2*self.printed.step(0,&entry_key(c)) as u8).collect();
        let p=crate::k::term_inline_prefix(&flags).unwrap();
        let lead=(p>>32) as usize;
        let settled=p as u32 as usize;
        """)
    section("inline","let lost = self.live","if move_up > 0", """
        let mut view=[0;4];
        assert!(crate::k::term_inline_view(u32::try_from(total).unwrap(),u32::try_from(bottom_of(lead.max(settled))).unwrap(),
            u32::try_from(rows).unwrap(),overlay.map_or(0,|g|u32::try_from(g.rows).unwrap()),u32::try_from(host.layer_rows().unwrap_or(0)).unwrap(),
            u32::try_from(self.live).unwrap(),u32::try_from(self.cursor_row).unwrap(),&mut view).unwrap());
        let [move_up,overlay_rows,from,show]=view.map(|v|v as usize);
        """)
    section("inline","let overlay_rows = overlay", "let painted = host.stage_slice(from", "")
    swap("inline","let mut through = lead;","")
    swap("inline","through = settled;","")
    swap("vt",r'out.matches("\x1b[6n").count()', 'crate::k::term_vt_queries(out.as_bytes()).unwrap() as usize')
    swap("vt","scrolled: Vec<String>,","scrolled: Vec<u32>, history: Vec<u8>,")
    swap("vt","scrolled: Vec::new(),","scrolled: Vec::new(), history: Vec::new(),")
    with (src/"vt.rs").open("a") as f:
        f.write(Path("oracle/adapter/scroll.rs").read_text())
    section("vt","let new = len.saturating_sub","self.parser.screen_mut().set_scrollback(0);","""
        let span=crate::k::term_vt_collect(u32::try_from(self.seen).unwrap(),u32::try_from(len).unwrap(),rows.get().into()).unwrap();
        let readable=span as u32 as usize;
        let missed=(span>>32) as u32;
        if missed>0 {append_row(&mut self.history,&mut self.scrolled,"",missed);}
        if readable>0 {
            self.parser.screen_mut().set_scrollback(readable);
            for line in self.parser.screen().rows(0,cols.get()).take(readable) {
                append_row(&mut self.history,&mut self.scrolled,&line,0);
            }
        }
        """)
    body("vt","pub fn text_since(", """
        let (_,cols)=self.parser.screen().size();
        let mut bytes=vec![0;self.history.len()];
        let n=crate::k::term_vt_since(&self.history,&self.scrolled,from as u64,&mut bytes).unwrap();
        bytes.truncate(n as usize);
        let mut ends=vec![n];
        for line in self.parser.screen().rows(0,cols.get()) {
            append_row(&mut bytes,&mut ends,&line,0);
        }
        String::from_utf8(bytes).unwrap()""")
    section("term/unix","if let Some((dark, start, end)) = parse_osc11_dark(&buf)", "\n                }\n            },", """
                    let reply=crate::k::term_unix_reply(&mut buf).unwrap();
                    if reply!=0 {
                        buf.truncate(reply as u32 as usize);
                        return (reply>>32==1,buf);
                    }""")
    section("handlers","let m = method.to_ascii_uppercase();","\n    }\n}","""
        let mut data=Vec::new();
        let mut ends=Vec::new();
        let mut bodies=Vec::new();
        let mut entries=Vec::new();
        for (verb,path,status,body) in &self.routes {
            data.extend_from_slice(verb.as_bytes());
            ends.push(data.len().try_into().unwrap());
            data.extend_from_slice(path.as_bytes());
            ends.push(data.len().try_into().unwrap());
            let span=crate::term_key(&mut bodies,body);
            entries.push(crate::k::TermResponse{status:(*status).into(),at:span.at,size:span.size});
        }
        let mut body=vec![0;bodies.len()+method.len()+url.len()+40];
        let result=crate::k::term_handlers_reply(method.as_bytes(),url.as_bytes(),&data,&ends,&bodies,&entries,&mut body).unwrap();
        assert_ne!(result,u64::MAX);
        body.truncate(result as u32 as usize);
        let headers=if result>>48!=0 {vec![(handler_text(4,"",""),handler_text(5,"",""))]} else {Vec::new()};
        Reply::Response{status:(result>>32) as u16,headers,body}""")
    with (src/"handlers.rs").open("a") as f:
        f.write(Path("oracle/adapter/handlers.rs").read_text())
    swap("handlers",'method.to_ascii_uppercase(),','handler_text(0,method,""),')
    swap("handlers",'format!("unhandled call \x60{source}\x60")','handler_text(1,"",source)')
    swap("handlers",'format!("no HTTP executor configured for {url}")','handler_text(2,"",url)')
    body("ibex","pub fn call(",Path("oracle/adapter/ibex.rs").read_text())
    swap("ibex",'format!("init ibex3: {e}")','ibex_message(true,&e.to_string())')
    with (src/"ibex.rs").open("a") as f:
        f.write("""
fn ibex_message(init:bool,error:&str)->String {
    let mut buf=vec![0;error.len()+24];
    let n=crate::k::term_ibex_message(init,error.as_bytes(),&mut buf).unwrap();
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}
""")
    body("measure","pub(crate) fn rows(",r"""
    if text.len()>crate::TERM_WINDOW {
        return Box::new(crate::term_long_rows(text,max_cols,preserve_ws,crate::TERM_WINDOW,crate::TERM_BATCH))
            as Box<dyn Iterator<Item=(usize,&str,usize)>+'_>;
    }
    let mut ends=Vec::new();
    let mut widths=Vec::new();
    for (i,g) in text.term_indices(true) {
        ends.push((i+g.len()).try_into().unwrap());
        widths.push(u8::try_from(cluster_cols(g)).unwrap());
    }
    let mut words=vec![0;3*(ends.len()+1)];
    let n=crate::k::term_measure_rows(text.as_bytes(),&ends,&widths,
        u32::try_from(max_cols.unwrap_or(0)).unwrap_or(u32::MAX),max_cols.is_some(),preserve_ws,&mut words).unwrap();
    assert!((n as usize)<=ends.len()+1);
    Box::new((0..n as usize).map(move|i|{
        let a=words[3*i] as usize;
        (a,&text[a..words[3*i+1] as usize],words[3*i+2] as usize)
    }))""",0)
    body("grid","fn sgr_colors(", """
        fn style(s:Style)->u64 {
            let rgb=|c:Option<Rgb>|c.map_or(0x1000000,|Rgb(r,g,b)|u32::from_be_bytes([0,r,g,b]) as u64);
            (rgb(s.bg)<<31)|(rgb(s.fg)<<6)|s.bold as u64|((s.faint as u64)<<1)|
            ((s.italic as u64)<<2)|((s.underline as u64)<<3)|((s.reverse as u64)<<4)|((s.strike as u64)<<5)
        }
        let mut buf=[0;64];
        let n=crate::k::term_grid_sgr(before.map_or(1<<56,style),style(s),colors as u32,&mut buf).unwrap();
        out.push_str(std::str::from_utf8(&buf[..n as usize]).unwrap());""",0)
    body("measure","pub fn cluster_cols(", """
        crate::term_cluster_width(g,crate::TERM_WINDOW) as usize""",0)
    body("measure","pub fn cols(", """
        let mut total=0;
        let mut widths=Vec::new();
        for part in self.glyphs.chunks(crate::TERM_BATCH) {
            widths.clear();
            widths.push(total);
            widths.extend(part.iter().map(|g|g.cols as u64));
            total=crate::k::term_measure_line(&widths).unwrap();
        }
        total as usize""")
    section("measure","let cols = cluster_cols(g);","byte_start: start + i,",r"""
        let glyph=if g.len()<=crate::TERM_WINDOW {
            crate::k::term_measure_glyph(g.as_bytes()).unwrap()
        } else { crate::term_cluster_width(g,crate::TERM_WINDOW) };
        (glyph!=0).then(|| Glyph {
            text: if glyph&256!=0 {"    ".into()} else {g.into()},
            cols: (glyph&255) as usize,
            """)
    section("measure","let preserve_ws = matches!", "let mut max_w_cols = 0;", """
        use exact_scene::text::WhiteSpace;
        let space=match request.paragraph.white_space {WhiteSpace::Pre=>1,WhiteSpace::PreWrap=>2,WhiteSpace::Nowrap=>3,_=>0};
        let (kind,width)=match request.width {AxisOffer::Definite(w)=>(2,w),AxisOffer::MinContent=>(1,0.0),AxisOffer::MaxContent=>(0,0.0)};
        let v=crate::k::term_measure_offer(space,kind,width).unwrap();
        let preserve_ws=v&0x200000000!=0;
        let max_cols=(v&0x100000000!=0).then(|| match v as u32 {
            u32::MAX=>crate::k::term_measure_columns(width).unwrap() as usize, n=>n as usize
        });
        """)
    section("measure","let mut max_w_cols = 0;", "\n    }\n}", """
        let dims=if joined.len()>crate::TERM_WINDOW {
            crate::term_dimensions(rows(&joined,max_cols,preserve_ws).map(|r|r.2),crate::TERM_BATCH)
        } else {
            let words=rows(&joined,max_cols,preserve_ws)
            .flat_map(|(start,line,w)|[u32::try_from(start).unwrap(),u32::try_from((start+line.len())).unwrap(),u32::try_from(w).unwrap()])
            .collect::<Vec<_>>();
            let mut dims=[0.0;3];
            assert!(crate::k::term_measure_metrics(&words,&mut dims).unwrap());
            dims
        };
        Metrics::new(dims[0],dims[1],dims[2])""")
    body("image","pub fn detect()", """
        let var=|k:&str|std::env::var(k).unwrap_or_default();
        match crate::k::term_image_protocol(var("EXACT_TERM_IMAGES").as_bytes(),!var("TMUX").is_empty(),
            var("TERM").as_bytes(),var("TERM_PROGRAM").as_bytes()).unwrap() {
            1=>Self::Kitty,2=>Self::Iterm,3=>Self::Blocks,_=>unreachable!()
        }""")
    body("image","pub fn write(self, out:", """
        let mut dst=vec![0;decoded.png.len().div_ceil(3)*4+128+decoded.png.len().div_ceil(3072)*12];
        let n=crate::k::term_image_write(self as u32+1,&decoded.png,cols as u64,rows as u64,&mut dst).unwrap();
        out.push_str(std::str::from_utf8(&dst[..n as usize]).unwrap());""")
    body("raster","fn blit_cells_raw(",Path("oracle/adapter/blit.inc").read_text(),0)
    body("raster","fn fit_rect(", """
        let mut dst=[0;4];
        let mut src=[0.0;4];
        let tag=match fit {ScaleFit::Contain=>1,ScaleFit::Cover=>2,ScaleFit::Stretch=>3};
        assert!(crate::k::term_raster_fit(rect.x,rect.y,rect.w,rect.h,src_w,src_h,tag,
            cell_px.0.into(),cell_px.1.into(),&mut dst,&mut src).unwrap());
        let [x,y,w,h]=dst;
        (CellRect{x,y,w,h},src[0],src[1],src[2],src[3])""",0)
    # Private palette helpers no longer have callers. Delete them from the
    # scratch library so a regression cannot silently fall back to Rust.
    section("color","    fn index(self,", "    pub(crate) fn write(", "")
    section("color","const ANSI:", "#[cfg(test)]", "")
    for i,(signature,args) in enumerate([("text","None,None"),("row_sgr","Some(y),None"),
                                        ("ansi","None,None"),("diff","None,before")]):
        body("grid","pub fn "+signature+"(",f"        self.render_projection({i},{args}).1")
    body("grid","pub fn diff_relative(", """
        let (row,bytes)=self.render_projection(4,None,Some(before));
        out.push_str(&bytes);
        row""")
    with (src/"grid.rs").open("a") as f:
        for module in ("pack","grid"):
            f.write("\n"+Path("oracle/adapter/"+module+".rs").read_text())
    swap("paint","stops: Vec<((i32, i32), usize)>,","stops: Vec<i32>, count: usize,")
    body("paint","pub(crate) fn caret_at(", """
        let n=crate::k::term_paint_caret(&self.stops[..2*self.count],row,col).unwrap();
        if n==0 {0} else {self.stops[self.stops.len()-n as usize] as usize}""")
    section("paint","struct FieldCell", "#[allow(clippy::too_many_arguments)]",
            "")
    section("paint","let width = rect.w.max(1) as usize;\n    let FieldLayout", "\n}\n\n#[cfg(test)]",
            Path("oracle/adapter/field_draw.inc").read_text())
    swap("term/unix","    let readable = PollFlags::IN | PollFlags::HUP | PollFlags::ERR;","")
    section("term/unix","let stdin_ready = fds[0]", "\n        }\n        Ok(_) => Ok(Some", """
            let flags=|i:usize|fds[i].revents().bits() as u32;
            let bits=crate::k::term_unix_ready(flags(0),wake_idx.map_or(0,flags),extra_idx.map_or(0,flags),
                PollFlags::IN.bits() as u32,PollFlags::OUT.bits() as u32,
                PollFlags::HUP.bits() as u32,PollFlags::ERR.bits() as u32).unwrap();
            Ok(Some((bits&1!=0,bits&2!=0,bits&4!=0,bits&8!=0,bits&16!=0)))""")

    with (src/"lib.rs").open("a") as f:
        f.write(Path("oracle/adapter/clusters.rs").read_text())
    for module in ("measure","input","host","paint","reload"):
        path=src/(module+".rs")
        text=path.read_text()
        main,sep,tests=text.partition("#[cfg(test)]\nmod tests")
        main=main.replace(".grapheme_indices(true)",".term_indices(false)").replace(".graphemes(true)",".term_clusters()")
        path.write_text(main+sep+tests+"\nuse crate::TerminalClusters as _;\n")

    section("raster","#[inline]\nfn fast_single_width","#[inline]\nfn sanitize_scalar","")
    body("raster","fn sanitize_scalar(", """
        let code=crate::k::term_raster_scalar(cp).unwrap();
        (code!=0).then(||(char::from_u32(code&0xffffff).unwrap(),(code>>24) as usize))""",0)
    section("inline","let (target_row, col) = match combined_grid.cursor", "let surface_update = {","""
        let mut dst=[0;128];
        let (cx,cy)=combined_grid.cursor.unwrap_or_default();
        let want=host.mode==Mode::Inline && host.has_layer();
        let v=crate::k::term_inline_cursor(u32::try_from(total_show).unwrap(),u32::try_from(row).unwrap(),u32::try_from(cx).unwrap(),u32::try_from(cy).unwrap(),
            self.queries[0],combined_grid.cursor.is_some(),self.mouse,want,false,&mut dst).unwrap();
        out.push_str(std::str::from_utf8(&dst[..(v&0x7fffffff) as usize]).unwrap());
        self.cursor_row=(v>>32) as usize;
        self.last=Some(combined_grid);
        self.mouse=want;
        if v&0x80000000!=0 {
            assert_eq!(crate::k::term_inline_pending(&mut self.queries,true,self.cursor_row as u32).unwrap(),1);
        }
        """)
    body("inline","pub fn finish(", """
        let mut dst=[0;128];
        let n=crate::k::term_inline_cursor(u32::try_from(self.live).unwrap(),u32::try_from(self.cursor_row).unwrap(),0,0,0,false,false,false,true,&mut dst).unwrap();
        out.push_str(std::str::from_utf8(&dst[..n as usize]).unwrap());""")
    body("paint","pub(crate) fn inner_content_rect(", """
        let mut r=[rect.x,rect.y,rect.w,rect.h];
        let (t,a,b,l)=paint_row.map_or((0.0,0.0,0.0,0.0),|p|(p.top,p.right,p.bottom,p.left));
        assert!(crate::k::term_paint_inner(&mut r,t,a,b,l).unwrap());
        let [x,y,w,h]=r;
        CellRect{x,y,w,h}""",0)
    body("paint","fn rgba_to_rgb(", "    pick_color(rgba,0,false)",0)
    body("paint","fn pick_color(", """
        let [none,r,g,b]=crate::k::term_paint_color(light,dark,is_dark).unwrap().to_be_bytes();
        (none==0).then_some(Rgb(r,g,b))""",0)
    section("reload","let mut x = 0i32;","\n    };\n    let head_style", """
        let mut ends=vec![0;text.len()];
        let mut spans=vec![0;3*text.len()];
        let n=crate::k::term_reload_line(text.as_bytes(),u32::try_from(cols).unwrap(),&mut ends,&mut spans).unwrap();
        let mut x=0;
        for t in spans[..n as usize].chunks_exact(3){
            grid.put(x,y,&text[t[0] as usize..t[1] as usize],t[2] as usize,style,clip);
            x+=i32::try_from(t[2]).unwrap();
        }""")
    body("vt","pub fn feed(", """
        let mut start=0;
        loop {
            let end=crate::k::term_vt_piece(bytes.as_bytes(),start).unwrap();
            if end==0 {break;}
            self.parser.process(&bytes.as_bytes()[start as usize..end as usize]);
            self.collect();
            start=end;
        }""")
    section("term/unix","let cols = ws.map_or(80", "\n    }\n}", """
        let (c,r,x,y)=ws.map_or((0,0,0,0),|w|(w.ws_col,w.ws_row,w.ws_xpixel,w.ws_ypixel));
        let mut d=[0;4];
        assert!(crate::k::term_unix_size(ws.is_some(),c.into(),r.into(),x.into(),y.into(),&mut d).unwrap());
        Self{cols:d[0] as usize,rows:d[1] as usize,cell_px_w:d[2] as u16,cell_px_h:d[3] as u16}""")
    section("term/unix","if alt_screen {", "let tty_fd = tty_file", """
        let mut step=[0];
        let mut buf=[0;64];
        let mut status=Ok(());
        loop {
            match crate::k::term_unix_guard(&mut step,alt_screen,status.is_ok(),&mut buf).unwrap() {
                0=>break,
                u32::MAX=>return Err(status.unwrap_err()),
                65=>status=out.flush(),
                n=>status=out.write_all(&buf[..n as usize])
            }
        }
        """)
    section("term/unix",r'let _ = out.write_all(b"\x1b[<u', "let stdin = io::stdin();","""
        let mut step=[4];
        let mut buf=[0;64];
        let mut ok=true;
        loop {
            match crate::k::term_unix_guard(&mut step,self.alt_screen,ok,&mut buf).unwrap() {
                66=>break,
                65=>ok=out.flush().is_ok(),
                n=>ok=out.write_all(&buf[..n as usize]).is_ok()
            }
        }
        """)
    section("host","for _ in 0..64 {","// Keep \x60pending_ack", """
        let mut steps=[0;3];
        let mut progress=false;
        loop {
            let op=crate::k::term_host_settle(&mut steps,async_mode,progress).unwrap();
            progress=false;
            match op {
                0=>break,
                1=>for (cap,reply) in self.calls.drain_replies(){
                    self.engine.deliver(&cap,reply);
                    progress=true;
                },
                2=>if let Some(sources)=self.calls.take_refresh_sources(){
                    let refs:Vec<_>=sources.iter().map(String::as_str).collect();
                    progress=self.engine.refresh_terminal_sources(&refs)?;
                },
                3=>progress=!matches!(self.engine.run(),exact_engine_api::Verdict::Idle
                        |exact_engine_api::Verdict::Ended|exact_engine_api::Verdict::Suspended),
                4=>{
                    let pending=self.engine.released_calls();
                    progress=self.dispatch_pending_calls(pending);
                },
                5=>for item in self.engine.take_work(){
                    let body=(!item.body.is_empty()).then(||std::str::from_utf8(&item.body).ok()).flatten();
                    let reply=self.http.fetch(&item.method,&item.url,body);
                    self.engine.deliver(&item.capability,reply);
                    progress=true;
                },
                _=>unreachable!()
            }
        }
        """)
    swap("host","if self.pending_ack.is_none() {\n            if let Some((rev", "if crate::k::term_host_revision(self.pending_ack.is_some(),false).unwrap()&1!=0 {\n            if let Some((rev")
    swap("host","if applied_now || self.pending_ack.is_none() {","if crate::k::term_host_revision(self.pending_ack.is_some(),applied_now).unwrap()&2!=0 {")
