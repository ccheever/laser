"""Extend the session's immutable live bridge with a list of name page handles."""
from pathlib import Path


def install_pages(root):
    bridge = root/"src/live_bridge.rs"
    body = bridge.read_text()
    for old, new in [
        ("    snapshot: Snapshot,", "    snapshot: Snapshot,\n    pages: Vec<Snapshot>,"),
        ("            snapshot: Snapshot::new(", "            pages: Vec::new(),\n            snapshot: Snapshot::new("),
    ]:
        assert body.count(old)==1
        body = body.replace(old, new)
    bridge.write_text(body+"\n"+Path(__file__).with_name("adapter").joinpath("pages.rs").read_text())
    source = root/"src/live_time.rs"
    body = source.read_text()
    left = body.index("        if streamed(&ctx.locale, &ctx.time_zone)")
    right = body.index("            dispatch(k::cp_clocks_stage_stream(", left)
    body = body[:left]+"""        if streamed(&ctx.locale, &ctx.time_zone) || !self.pages.is_empty() {
            let mut pages = self.pages.iter();
            let mut first = Some(old.key.as_slice()).filter(|key| !key.is_empty());
            let mut right = chunks(ctx);
            let mut b = Vec::with_capacity(PAGE);
            let mut state = [0; 2];
            let mut tail = [0; 704];
            loop {
                let loan;
                let a = if let Some(key) = first.take() {
                    key
                } else if let Some(page) = pages.next() {
                    loan = page.lend()?;
                    &loan.key[1..]
                } else {
                    &[]
                };
                b.clear();
                b.extend(right.by_ref().take(PAGE));
                if a.is_empty() && b.is_empty() {
                    break;
                }
                dispatch(k::cp_clocks_context_chunk(a, &b, &mut state, &mut tail))?;
            }
"""+body[right:]
    marker = "                snapshot: Snapshot::new("
    assert body.count(marker)==1
    source.write_text(body.replace(marker, "                pages: keep_pages(ctx)?,\n"+marker))
