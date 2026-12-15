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
replace("bytes.extend_from_slice(&MAGIC", "Writer { bytes", """bytes.resize(8, 0);
        assert_eq!(port_canvas::ffi::canvas_writer_new(&mut bytes).unwrap(), 8);
        """)
replace("self.bytes.reserve(8", "self.ops += 1", """let values: Vec<_> = operands.iter().map(|v| v.to_bits()).collect();
        let at = self.bytes.len();
        self.bytes.resize(at + 8 + 8 * values.len(), 0);
        let end = port_canvas::ffi::canvas_writer_op(&mut self.bytes, at.try_into().unwrap(), op as u32, &values).unwrap();
        assert_eq!(end as usize, self.bytes.len());
        """)
replace("pub fn draws_text(", "\n}", """pub fn draws_text(bytes: &[u8]) -> bool {
    port_canvas::ffi::canvas_draws_text(bytes).unwrap()""")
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
s=p.read_text()
replace("    /// "+chr(96)+"self × m", "    /// The six list operands.", "")
replace("/// The end angle Chrome", "/// One "+chr(96)+"roundRect", "")
# Preserve the radius type and the complete cfg(test) section.
start=s.index("pub struct Radius")
end=s.index("}",start)+1
s=s[:end]+"\n"+Path(__file__).with_name("geom.rs").read_text()+s[s.index("#[cfg(test)]"):]
p.write_text(s)
p=p.with_name("path2d.rs")
s=p.read_text()
replace("struct Scan<","#[cfg(test)]",Path(__file__).with_name("svg.rs").read_text())
p.write_text(s)
