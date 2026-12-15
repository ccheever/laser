"""The measured-leaf registry and preflight can finish before any block call."""
from pathlib import Path
def install_dependency(work,record):
    src=work/"layout/api/src"
    def adapter(name):return (Path(__file__).parent/"adapter"/(name+".rs")).read_text()
    leaf=src/"leaf.rs"
    text=leaf.read_text()
    start=text.index("{",text.index("pub fn fixed(size:"))+1
    stop=text.index("\n    }",start)
    if record:
        body="""let m="""+text[start:stop]+""";
        let mut r=[0;24];r[0]=34;r[1]=size[0].raw() as u32;r[2]=size[1].raw() as u32;
        let [a,b]=m.contributions;let mut d=[0;16];
        d[..9].copy_from_slice(&[m.size[0].raw() as u32,m.size[1].raw() as u32,m.has_natural_size as u32,
            a.min_content.raw() as u32,a.max_content.raw() as u32,b.min_content.raw() as u32,b.max_content.raw() as u32,
            m.ratio.is_some() as u32,m.baseline.is_some() as u32]);
        lb_native::record_packet(&r,&d);m"""
    else:
        body="frame_posted(size)"
        text+=adapter("bridge")+adapter("post")
    leaf.write_text(text[:start]+body+text[stop:])
    path=src/"style/admission.rs"
    text=path.read_text()
    start=text.index("let admitted = self.display")
    stop=text.index("if !admitted {",start)
    if record:
        body=text[start:stop]+"""let mut r=[0;24];r[0]=35;r[1]=self.display as u32;r[2]=*k as u32;
        let mut d=[0;16];d[0]=admitted as u32;lb_native::record_packet(&r,&d);"""
    else:
        body="let admitted=frame_keyword(self.display,*k);"
        text+=adapter("bridge")+adapter("keyword")
    path.write_text(text[:start]+body+text[stop:])
