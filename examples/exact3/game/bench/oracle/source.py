"""Join the ordered crate with its two flat vendor dependencies."""
def joined(here, manifest):
    parts=[]
    for name in (here/manifest).read_text().split():
        text=(here/name).read_text()
        if name=="saved.lsrk": text=text.replace("pub record ", "record ")
        if name=="journal.lsrk": text=text.replace('from "saved.lsrk" import GbSaved\n', '')
        parts.append(text)
    return "\n".join(parts)
