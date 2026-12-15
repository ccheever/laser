import shutil
from pathlib import Path
def adapt(svg,d):
    src=svg/"src"
    def replace(name,start,end,part):
        path=src/(name+".rs")
        s=path.read_text()
        body=Path("oracle/adapter/"+part+".rs").read_text() if part else ""
        path.write_text(s[:s.index(start)]+body+"\n"+s[s.index(end,s.index(start)):])
    shutil.copy("oracle/adapter/build.rs",svg)
    shutil.copy(d/"svg.rs",src/"bindings.rs")
    replace("css","/// Element class names","#[cfg(test)]\nmod tests","css")
    replace("xml","/// The events of","#[cfg(test)]","xml")
    shutil.copy("oracle/adapter/values.rs",src)
    shutil.copy("oracle/adapter/lower.rs",src)
    replace("lib","pub fn parse(text:", "#[cfg(test)]", "parse")
    replace("lib","impl Natural","/// A minimal lowered","natural")
    replace("lib","/// Whether `bytes`","/// Parse a document",None)
    with (src/"lib.rs").open("a") as f:
        f.write('\ninclude!("bindings.rs");\n')
