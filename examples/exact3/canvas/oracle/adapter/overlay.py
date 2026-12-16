from pathlib import Path
p=Path("canvas/src/seam.rs")
s=p.read_text()
p.write_text(s[:s.index("struct Cursor")] + Path(__file__).with_name("seam.rs").read_text() + s[s.index("#[cfg(test)]"):])
p=Path("canvas/src/list.rs")
s=p.read_text()
def replace(start,end,body):
    global s
    at=s.index(start)
    s=s[:at]+body+s[s.index(end,at):]
s=s.replace("use exact_num::{Fixed, Shortest};","")
replace("/// A string as list operands", "/// One decoded record.", Path(__file__).with_name("writer.rs").read_text())
s=s.replace("match code {", """let mut buf = [0; 64];
                if read_code(code, &mut buf)==0 { return None; }
                match code {""",1)
s=s.replace("match self { $(Op::$name => $arity,)* }","""let mut buf=[0;64];
                assert_ne!(read_arity(self as u32, &mut buf),0);
                (buf[0]!=254).then_some(buf[0] as usize)""")
s=s.replace("match self { $(Op::$name => stringify!($name),)* }","""let mut buf=[0;64];
                let n=read_name(self as u32, &mut buf) as usize;
                match std::str::from_utf8(&buf[1..n]).unwrap() {
                    $(stringify!($name) => stringify!($name),)* _=>unreachable!()
                }""")
s=s.replace("self.raw.len() / 8","self.raw.chunks(WINDOW).map(|part| ffi::canvas_record_len(part).unwrap() as usize).sum()")
s=s.replace("self.raw.is_empty()", "self.len()==0")
s=s.replace("(0..self.len()).map(|i| self.at(i))","""let mut i=0;
        std::iter::from_fn(move || {
            let mut dst=[0;1];
            let chunk=i/(WINDOW/8);
            let part=self.raw.chunks(WINDOW).nth(chunk)?;
            let next=ffi::canvas_operand_next(part,(i%(WINDOW/8)) as u32,&mut dst).unwrap();
            if next==0 { return None; }
            i+=1;
            Some(f64::from_bits(dst[0]))
        })""")
replace("impl std::fmt::Display for Malformed", "#[cfg(test)]",Path(__file__).with_name("list.rs").read_text()+"\n")
replace("        f64::from_le_bytes(self.raw", "\n    }", """        let mut word=[0;1];
        let part=self.raw.chunks(WINDOW).nth(i/(WINDOW/8)).expect("operand index");
        let next=ffi::canvas_operand_next(part,(i%(WINDOW/8)) as u32,&mut word).unwrap();
        assert_ne!(next,0,"operand index out of range");
        f64::from_bits(word[0])""")
# Separate callers outside ops! so track_caller distinguishes all three.
for entry in ("read_code", "read_arity", "read_name"):
    s += f"""
fn {entry}(code: u32, dst: &mut [u8]) -> u32 {{
    ffi::canvas_opcode(code, dst).unwrap()
}}
"""
p.write_text(s)
p.with_name("outline.rs").write_text(Path(__file__).with_name("outline.rs").read_text())
p=p.with_name("font.rs")
s=p.read_text().replace("use std::fmt::Write as _;","")
replace("impl TextEngine for Estimate {","/// " + chr(96)+"TextMetrics"+chr(96)+", as","")
replace("pub fn baseline_shift(raw:","#[cfg(test)]","")
s=s[:s.rindex("}",0,s.index("#[cfg(test)]"))+1]+"\n"+s[s.index("#[cfg(test)]"):]
replace("impl Default for Font {","/// One run to measure:",Path(__file__).with_name("font.rs").read_text())
replace("        let at = |i: usize|", "        RawMetrics {", """        let mut raw=[0.;11];
        assert!(ffi::canvas_raw_metrics(v,&mut raw).unwrap());
        let at=|i:usize|raw[i];
""")
p.write_text(s)
p=p.with_name("geom.rs")
s=p.read_text().replace("use std::f64::consts::{FRAC_PI_2, TAU};", "#[cfg(test)] use std::f64::consts::{FRAC_PI_2, TAU};")
replace("impl Default for Matrix", "impl Matrix {", "")
replace("    /// From six numbers.", "\n}", "")
replace("/// The end angle Chrome", "/// One "+chr(96)+"roundRect", "")
# Preserve the radius type and the complete cfg(test) section.
start=s.index("pub struct Radius")
end=s.index("}",start)+1
s=s[:end]+"\n"+Path(__file__).with_name("geom.rs").read_text()+s[s.index("#[cfg(test)]",end):]
p.write_text(s)
p=p.with_name("path2d.rs")
s=p.read_text()
s=s.replace("use crate::geom::{self, Matrix, Radius, Seg};","use crate::geom::{Matrix, Radius};").replace("use crate::outline::Outline;","")
replace("#[derive(Debug, Clone, Default)]", "/// "+chr(96)+"Path2D"+chr(96)+".", "")
replace("macro_rules! finite", "impl Path2d {", "")
replace("        let segments = self.d().segs.clone();","    /// "+chr(96)+"fill(path)", """
        let data=self.d();
        let segments: Vec<_>=crate::list::records(&data.bytes).unwrap().into_iter().map(|r|match r.op {
            Op::MoveTo => PathSeg::Move(r.at(0), r.at(1)),
            Op::LineTo => PathSeg::Line(r.at(0), r.at(1)),
            Op::QuadTo => PathSeg::Quad(r.at(0), r.at(1), r.at(2), r.at(3)),
            Op::CubicTo => PathSeg::Cubic(r.at(0), r.at(1), r.at(2), r.at(3), r.at(4), r.at(5)),
            Op::ClosePath => PathSeg::Close,
            _=>unreachable!()
        }).collect();
        drop(data);
        #[cfg(test)]
        {self.d().copied_segments+=segments.len();}
        segments
    }
}
""" + Path(__file__).with_name("path.rs").read_text())
replace("struct Scan<","#[cfg(test)]",Path(__file__).with_name("svg.rs").read_text())
p.write_text(s)
p=p.with_name("context")/"image.rs"
s=p.read_text()
replace("#[derive(Default)]\nstruct ImageState", "/// HTML's `PredefinedColorSpace`",Path(__file__).with_name("table.rs").read_text())
replace("impl ImageData {", "    /// The same, with",Path(__file__).with_name("image.rs").read_text().rstrip()[:-1])
replace("        let all = source", "\n    }\n}", """        let mut args = Vec::new();
        if let Some(v)=source {args.extend(v);}
        args.extend(dest);
        if let Some(v)=size {args.extend(v);}
        if !ffi::canvas_draw_request(&args).unwrap() || !self.paints(){return;}
        let Some((w,h))=self.image_size(src) else {return};
        let mut ops=[0.;9];
        if ffi::canvas_draw_image(w,h,&args,&mut ops[1..]).unwrap(){
            ops[0]=self.image_id(src) as f64;
            self.op(Op::DrawImage,&ops);
        }""")
mark="        let all = [dx, dy, dirty_x, dirty_y, dirty_width, dirty_height];"
assert s.count(mark)==1
s=s[:s.index(mark)]+mark+"""
        let mode=match (data.color_space,self.color_space()){
            (a,b) if a==b=>0,
            (ColorSpace::Srgb,_)=>1,
            (ColorSpace::DisplayP3,_)=>2,
        };
        let mut words=vec![0.;4+data.data.len()/4];
        let count=ffi::canvas_put_image(data.width,data.height,mode,&data.data,&all,&mut words).unwrap();
        if count== -1 {return throw("TypeError","Value is not of type 'long'.");}
        assert!(count>=0);
        if count>0 {self.g().op(Op::PutImageData,&words[..count as usize]);}
        Ok(())
    }
}
"""
p.write_text(s)
p=p.with_name("text.rs")
s=p.read_text()
s=s.replace("self, Estimate, Font", "self, Font")
replace("fn spacing(", "impl Context2d {", Path(__file__).with_name("text.rs").read_text())
methods=[]
for tag,(name,key) in enumerate([("text_align","align"),("text_baseline","baseline"),("direction","direction"),("font_kerning","kerning"),("text_rendering","rendering"),("font_variant_caps","font.caps"),("font_stretch","font.stretch")]):
    cast="f64" if tag==6 else "u8"
    methods.append(f"""
    /// Set {name}.
    pub fn set_{name}(&self,v:&str) {{
        let mut g=self.g();
        let field=&mut g.state.text.{key};
        *field=ffi::canvas_set_text({tag},v.as_bytes(),(*field).into()).unwrap() as {cast};
    }}
    /// Current {name}.
    pub fn {name}(&self)->String {{
        let mut out=[0;32];
        let n=ffi::canvas_get_text({tag},self.g().state.text.{key}.into(),&mut out).unwrap();
        String::from_utf8(out[..n as usize].to_vec()).unwrap()
    }}
""")
replace("    fn set_enum(", "    /// "+chr(96)+"letterSpacing = v", "".join(methods))
p.write_text(s)
p=p.parent.parent/"lib.rs"
s=p.read_text()
replace("    matches!(k, 1 | 2 | 5 | 7 | 9)", "\n}", """    u32::try_from(k).is_ok_and(|n| port_canvas::ffi::canvas_composite_clips_extent(n).unwrap())""")
p.write_text(s)
s=s.replace("pub use exact_motion::color::css as color;", Path(__file__).with_name("color.rs").read_text())
replace("    /// Whether "+chr(96)+"other", "/// What one draw", "}\n")
s=s[:s.index("impl std::fmt::Display for DrawError")]+Path(__file__).with_name("causes.rs").read_text()
p.write_text(s)
p=p.with_name("context.rs")
p.write_text(p.read_text().replace("c.serialize()", "color::serialize(c)"))
s=p.read_text()
s=s.replace("self.writer.len() + 8 + operands.len() * 8 > SEAL_BYTES && !self.writer.is_empty()", "port_canvas::ffi::canvas_seal_before(self.writer.len() as u64,u32::try_from(operands.len()).expect(\"operand count exceeds u32\")).unwrap()")
s=s.replace("self.next_id += 1;", "self.next_id=port_canvas::ffi::canvas_next_id(id).unwrap().try_into().unwrap();")
s=s.replace("self.id == other.id && Arc::ptr_eq(&self.inner, &other.inner)", "port_canvas::ffi::canvas_same_object(Arc::as_ptr(&self.inner) as u64,Arc::as_ptr(&other.inner) as u64,self.id,other.id).unwrap()")
s=s.replace("!Arc::ptr_eq(&gradient.inner, &self.inner)","!port_canvas::ffi::canvas_same_object(Arc::as_ptr(&gradient.inner) as u64,Arc::as_ptr(&self.inner) as u64,0,0).unwrap()")
replace("        match (fill, paint) {", "    /// A new id for a gradient", """        let (tag,values)=match paint {
            Paint::Color(c,text)=>(0,self.env.operands(*c,text.as_deref()).to_vec()),
            Paint::Gradient(id)=>(1,vec![*id as f64]),
            Paint::Pattern(id)=>(2,vec![*id as f64]),
        };
        self.op(Op::from_code(port_canvas::ffi::canvas_paint_code(fill,tag).unwrap()).unwrap(),&values);
    }

""")
s=s.replace("if !offset.is_finite() {","let check=port_canvas::ffi::canvas_stop_check(offset).unwrap(); if check==1 {",1).replace("if !(0.0..=1.0).contains(&offset) {","if check==2 {",1)
s=s.replace("if ![x0, y0, x1, y1].iter().all(|v| v.is_finite()) {","if port_canvas::ffi::canvas_gradient_check(30,&[x0,y0,x1,y1]).unwrap()!=0 {")
s=s.replace("if ![start_angle, x, y].iter().all(|v| v.is_finite()) {","if port_canvas::ffi::canvas_gradient_check(33,&[start_angle,x,y]).unwrap()!=0 {")
s=s.replace("if ![x0, y0, r0, x1, y1, r1].iter().all(|v| v.is_finite()) {","let status=port_canvas::ffi::canvas_gradient_check(31,&[x0,y0,r0,x1,y1,r1]).unwrap(); if status==1 {")
s=s.replace("if r0 < 0.0 || r1 < 0.0 {","if status>1 {").replace('if r0 < 0.0 { "r0" }','if status==2 { "r0" }')
s=s.replace("let (s, c) = angle.sin_cos();","let mut pair=[0.;2]; assert!(port_canvas::ffi::canvas_rotation(angle,&mut pair).unwrap()); let [s,c]=pair;")
s=s.replace("let (s, c) = (-angle).sin_cos();","assert!(port_canvas::ffi::canvas_rotation(-angle,&mut pair).unwrap()); let [s,c]=pair;")
p.write_text(s)
p=p.with_name("context")/"image.rs"
s=p.read_text()
s=s.replace("self.id == other.id && Arc::ptr_eq(&self.inner, &other.inner)", "ffi::canvas_same_object(Arc::as_ptr(&self.inner) as u64,Arc::as_ptr(&other.inner) as u64,self.id,other.id).unwrap()")
s=s.replace("!Arc::ptr_eq(&pattern.inner, &self.inner)","!ffi::canvas_same_object(Arc::as_ptr(&pattern.inner) as u64,Arc::as_ptr(&self.inner) as u64,0,0).unwrap()")
replace("        if !m.operands().iter()", "        lock(&self.inner).op(Op::PatternTransform", """        let mut ops=[0.;7];
        if !ffi::canvas_pattern_matrix(self.id,&m.operands(),&mut ops).unwrap() {
            return throw("TypeError", "The matrix has non-finite entries.");
        }
""")
replace("        let rep = match repetition {", "        let mut g = self.g();", """        let rep=ffi::canvas_repetition(repetition.as_bytes()).unwrap();
        if rep==4 {
            return throw("SyntaxError",format!("The provided type ('{repetition}') is not one of 'repeat', 'no-repeat', 'repeat-x', or 'repeat-y'."));
        }
""")
p.write_text(s)
# State fields and FIFO rows are generated from fields.lsrk.
p=Path("canvas/src/context.rs")
s=p.read_text().replace("use crate::COMPOSITE;", "use port_canvas::ffi;")
replace("    line_width: f64,", "    pub(crate) dash:", "    pen: ffi::canvas_Pen,\n")
replace("    dash_offset: f64,", "    shadow_color:", "")
replace("    shadow_blur: f64,", "    pub(crate) text:", "")
replace("            line_width: 1.0,", "            dash: Vec::new()", "            pen: ffi::canvas_pen_default().unwrap(),\n")
replace("            dash_offset: 0.0,", "            shadow_color: (", "")
replace("            shadow_blur: 0.0,", "            text: TextState", "")
replace("    colors: Vec<", "\n", """    colors: [ffi::canvas_Swatch; COLOR_CACHE],
    color_pool: Vec<u8>,""")
replace("        if let Some((_, c, text)) = self.colors", "    pub(crate) fn note", """        let mut rgba=[0.;4];
        let mut css=[0;256];
        let mut size=[0];
        self.color_pool.resize(self.color_pool.len()+v.len()+css.len(),0);
        let result=ffi::canvas_cached_color(v.as_bytes(),color::linked(),&mut self.colors,&mut self.color_pool,&mut size,&mut rgba,&mut css).unwrap();
        self.color_pool.truncate(size[0] as usize);
        let c=Rgba {r:rgba[0] as u8,g:rgba[1] as u8,b:rgba[2] as u8,a:rgba[3]};
        match result as u32 {
            0=>None,
            1=>Some((c,None)),
            2=>Some((c,Some(Arc::from(std::str::from_utf8(&css[..(result>>32) as usize]).unwrap())))),
            3=>Some((self.env.current_color.unwrap_or(Rgba::BLACK),None)),
            _=>unreachable!(),
        }
    }

""")
replace("    /// `lineWidth = v", "    // --- Fill and stroke styles", Path(__file__).with_name("pen.rs").read_text())
replace("    /// `globalAlpha = v", "    // --- Shadows", "")
s=s[:s.index("    /// `shadowBlur = v")]+"}\n"
p.write_text(s)

p=Path("canvas/src/context.rs")
s=p.read_text().replace("pub(crate) image_ids: Vec<(String, u32)>,", """pub(crate) image_ids: Vec<ffi::canvas_ImageKey>,
    image_keys: Vec<u8>,
    image_order: Vec<u32>,""")
p.write_text(s)
p=p.with_name("context")/"image.rs"
s=p.read_text().replace("use crate::list::{text_operands, Op};","use crate::list::Op;")
replace("        if let Some((_, id)) = self.image_ids", "    #[allow(clippy::too_many_arguments)]", """        let pos=self.image_keys.len();
        self.image_keys.resize(pos+src.len(),0);
        self.image_order.resize(self.image_ids.len()+1,0);
        let mut row=ffi::canvas_ImageKey::default();
        let mut args=vec![0.;src.len()+1];
        let result=ffi::canvas_image_key(src.as_bytes(),&self.image_ids,self.next_id,&mut self.image_keys,&mut self.image_order,&mut row,&mut args).unwrap();
        let n=(result>>32) as usize;
        if n==0 {
            self.image_keys.truncate(pos);
        } else {
            self.next_object();
            self.op(Op::Image,&args[..n]);
            self.image_ids.push(row);
        }
        result as u32
    }

""")
p.write_text(s)

p=Path("canvas/src/lib.rs")
s=p.read_text().replace("Debug, Clone, Copy, PartialEq, Default)]\npub struct Frame","Debug, Clone, Copy, PartialEq)]\npub struct Frame")
s+="""
impl Default for Frame {
    fn default()->Self {
        let f=port_canvas::ffi::canvas_default_frame().unwrap();
        Self{time:f.time,mounted:f.mounted,cause:Causes(f.cause),width:f.width,height:f.height,
             pixel_width:f.pixel_width,pixel_height:f.pixel_height,scale:f.scale}
    }
}
"""
p.write_text(s)
