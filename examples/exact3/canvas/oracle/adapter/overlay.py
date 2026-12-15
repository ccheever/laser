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
s=s.replace("bytes.clamp(HEADER, SEAL_BYTES)", "ffi::canvas_writer_capacity(bytes as u64).unwrap() as usize")
replace("bytes.extend_from_slice(&MAGIC", "Writer { bytes", """bytes.resize(8, 0);
        assert_eq!(port_canvas::ffi::canvas_writer_new(&mut bytes).unwrap(), 8);
        """)
replace("self.bytes.reserve(8", "self.ops += 1", """let values: Vec<_> = operands.iter().map(|v| v.to_bits()).collect();
        let at = self.bytes.len();
        self.bytes.resize(at + 8 + 8 * values.len(), 0);
        let state=((self.ops as u64)<<32)|at as u64;
        let result=ffi::canvas_writer_push(&mut self.bytes,state,op as u32,&values).unwrap();
        assert_eq!(result as u32 as usize,self.bytes.len());
        self.ops=(result>>32) as usize;
        """)
s=s.replace("self.ops += 1;","")
replace("/// A string as list operands", "/// Appends records", "")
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
replace("impl Font {","/// One run to measure:",Path(__file__).with_name("font.rs").read_text())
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
replace("struct Scan<","#[cfg(test)]",Path(__file__).with_name("svg.rs").read_text())
p.write_text(s)
p=p.with_name("context")/"image.rs"
s=p.read_text()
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
replace("        let squeeze = max_width", "        text_operands(&text, &mut rec);", """        let t=&self.state.text;
        let mut rec=vec![0.;4];
        if !port_canvas::ffi::canvas_position(&raw.to_array(),x,y,max_width.unwrap_or(0.),max_width.is_some(),self.rtl(),t.align.into(),t.baseline.into(),&mut rec).unwrap() {return;}
        self.send_font();
""")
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
