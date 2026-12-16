"""Compile the original decision blocks. Only the surrounding host is a fixture."""
from pathlib import Path


def reference(root):
    src=root/"session/src"
    undo=(src/"hosts/undo.rs").read_text()
    style=(src/"hosts/style.rs").read_text()
    permits=(src/"paint_requests.rs").read_text()

    def part(text,start,stop):
        i=text.index(start)
        return text[i:text.index(stop,i+len(start))]

    blocks={
        "PERMIT":part(permits,"const PREPARING:", "struct Request {"),
        "ROUTE":part(undo,"    fn undo_with(","\n}\n"),
        "EXPECT":part(undo,"        self.available()?;", "        let app = entry.parent()"),
        "REFUSALS":part(undo,"fn source_moved(", "impl Running {"),
        "REVISION":part(style,"            if exact_session_host::revision(dir)", "            let compiled = match"),
        "PROTOCOL":part(style,"pub(super) fn protocol_refusal(", "fn protocol_error("),
        "STAGE":part(style,'format!("`{name}` cannot stage',',\n                            ).fix'),
        "REPLAY":part(style,"format!(\n                        \"the style edit requires",',\n                )'),
        "RESTORE":part(style,"match &restore {",',\n                        );'),
    }
    text=Path("oracle/reference.rs").read_text()
    for name,body in blocks.items():
        token="/*"+name+"*/"
        assert text.count(token)==1
        text=text.replace(token,body)
    return text
