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
                if ffi::canvas_opcode(code, &mut buf).unwrap()==0 { return None; }
                match code {""",1)
s=s.replace("match self { $(Op::$name => $arity,)* }","""let mut buf=[0;64];
                assert_ne!(ffi::canvas_opcode(self as u32, &mut buf).unwrap(),0);
                (buf[0]!=254).then_some(buf[0] as usize)""")
s=s.replace("match self { $(Op::$name => stringify!($name),)* }","""let mut buf=[0;64];
                let n=ffi::canvas_opcode(self as u32, &mut buf).unwrap() as usize;
                match std::str::from_utf8(&buf[1..n]).unwrap() {
                    $(stringify!($name) => stringify!($name),)* _=>unreachable!()
                }""")
s=s.replace("self.raw.len() / 8","ffi::canvas_record_len(self.raw).unwrap() as usize")
s=s.replace("self.raw.is_empty()", "self.len()==0")
s=s.replace("(0..self.len()).map(|i| self.at(i))","""let mut i=0;
        std::iter::from_fn(move || {
            let mut dst=[0;1];
            let next=ffi::canvas_operand_next(self.raw,i,&mut dst).unwrap();
            if next==0 { return None; }
            i=next;
            Some(f64::from_bits(dst[0]))
        })""")
replace("impl std::fmt::Display for Malformed", "#[cfg(test)]",Path(__file__).with_name("list.rs").read_text()+"\n")
replace("        f64::from_le_bytes(self.raw", "\n    }", """        assert!(i<self.len());
        f64::from_bits(ffi::canvas_record_word(self.raw,i as u32).unwrap())""")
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
replace("#[derive(Default)]\nstruct ImageState", "#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]",Path(__file__).with_name("table.rs").read_text())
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
