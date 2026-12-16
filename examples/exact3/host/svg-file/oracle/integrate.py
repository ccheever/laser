import shutil
from pathlib import Path
def adapt(svg,d):
    src=svg/"src"
    suffixes = {path:path.read_text().split("#[cfg(test)]\nmod tests",1)[1]
                for path in (src/"lib.rs",src/"xml.rs",src/"css.rs")}
    def replace(name,start,end,part):
        path=src/(name+".rs")
        s=path.read_text()
        body=Path("oracle/adapter/"+part+".rs").read_text() if part else ""
        path.write_text(s[:s.index(start)]+body+"\n"+s[s.index(end,s.index(start)):])
    shutil.copy("oracle/adapter/build.rs",svg)
    shutil.copy(d/"svg.rs",src/"bindings.rs")
    replace("lib","impl fmt::Display for Error","impl std::error::Error","display")
    replace("css","impl fmt::Display for Limit","/// Element class names","limit")
    replace("css","/// Element class names","#[cfg(test)]\nmod tests","css")
    replace("xml","/// The events of","#[cfg(test)]","xml")
    shutil.copy("oracle/adapter/values.rs",src)
    shutil.copy("oracle/adapter/lower.rs",src)
    replace("lib","pub fn parse(text:", "#[cfg(test)]", "parse")
    replace("lib","impl Natural","/// A minimal lowered","natural")
    replace("lib","/// Whether `bytes`","/// Parse a document",None)
    for path,suffix in suffixes.items():
        assert path.read_text().endswith(suffix)
    path=src/"lib.rs"
    path.write_text(path.read_text().replace("mod css;", "#[cfg(test)]\nmod css;"))
    with (src/"lib.rs").open("a") as f:
        f.write("\n"+Path("oracle/adapter/pages.rs").read_text())
        f.write('\ninclude!("bindings.rs");\n')
