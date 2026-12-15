from pathlib import Path
here=Path(__file__).parent
def apply(dest):
    root=dest/"kernel/style/src"
    for name in ["corner","shape","clip"]:
        f=root/(name+".rs")
        old=f.read_text()
        data=(here/f.name).read_text()
        if name=="corner":
            text=old[:old.index("    /// One to four corner")]+"}\n"+data+"\n"+old[old.index("#[cfg(test)]"):]
        if name=="shape":
            text=old[:old.index("impl ShapeLength")]+old[old.rindex("#[derive",0,old.index("pub enum ShapeRadius")):old.index("impl ShapeRadius")]+old[old.rindex("#[derive",0,old.index("pub enum BasicShape")):old.index("impl CssShape")]+data+old[old.index("impl ShapeOutside"):old.index("fn center()")]+old[old.index("#[cfg(test)]"):]
        if name=="clip":
            text=old[:old.index("    /// [`Self::parse`]")]+old[old.index("    pub fn rule"):old.index("    /// Canonical CSS")]+ "}\n"+data+"\n"+old[old.index("#[cfg(test)]"):]
        f.write_text(text)
