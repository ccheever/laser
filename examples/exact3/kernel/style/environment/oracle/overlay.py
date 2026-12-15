from pathlib import Path
import re

def apply(dest):
    root=dest/"kernel/style/src/style"
    here=Path(__file__).parent
    p=root/"cells.rs"
    c=p.read_text()
    units=(here.parent/'units.lsrk').read_text()
    names=dict(re.findall(r'^const KS_CELL_(\w+): [^=]+=b?(.+)$',units,re.M))
    constants=''.join(f'pub const {key}: f32 = f32::from_bits({names[key]});\n'
                      for key in ('COLUMN','ROW'))
    constants+='const EXPECTED: [&str;3] = ['+','.join(names[k] for k in ('LENGTH','PIXELS','SIGN'))+'];\n'
    p.write_text(c[:c.index("/// One column")]+constants+(here/"cells.rs").read_text()+"\n"+c[c.index("#[cfg(test)]"):])
    p=root/"env.rs"
    c=p.read_text()
    c=c[:c.index("struct Hooks")]+"pub const ENV_NAMES"+c.split("pub const ENV_NAMES",1)[1]
    c=c[:c.index("/// A controller region")]+(here/"env.rs").read_text()+"\n"+c[c.index("/// A calculation's CSS text"):]
    def method(impl,sig,body):
        nonlocal c
        pos=c.index("impl "+impl+" {")
        start=c.index("{",c.index("pub fn "+sig+"(",pos))+1
        end=c.index("\n    }",start)
        c=c[:start]+"\n        "+body+c[end:]
    for ty,func in [("SegmentVar","segment_var"),("TitleBarVar","title_bar_var"),("Edge","edge")]:
        method(ty,"from_name",f"Self::ALL.get(k::ks_{func}_from_name(name.as_bytes()).unwrap() as usize).copied()")
    method("Region","from_name","let n=k::ks_region_from_name(name.as_bytes()).unwrap(); Some((*Self::ALL.get((n>>8) as usize)?,*Edge::ALL.get((n&255) as usize)?))")
    for ty,func in [("SegmentVar","segment_var"),("TitleBarVar","title_bar_var")]:
        method(ty,"of",f"f32::from_bits(k::ks_{func}_of(self as u32,rectangle(rect)).unwrap())")
    method("Rect","is_finite","k::ks_rect_is_finite(rectangle(self)).unwrap()")
    method("Env","segments_consistent","k::ks_env_segments_consistent(self.cols.into(),self.rows.into(),u32::try_from(self.segments.len()).unwrap_or(u32::MAX)).unwrap()")
    method("Env","segment","self.segments.get(k::ks_env_segment(self.cols.into(),self.rows.into(),u32::try_from(self.segments.len()).unwrap_or(u32::MAX),x.into(),y.into()).unwrap() as usize)")
    p.write_text(c)
