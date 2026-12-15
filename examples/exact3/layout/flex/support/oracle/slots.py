def wire(src,body,replace,base):
    if not replace:
        a=body.index("            let clean_prev = prev.is_some_and")
        b=body.index("            match {let t=child_is_simple_inner",a)
        s=body[a:b].replace("let clean_prev","let mut old=None;let clean_prev").replace("pe == cinfo.epoch","{old=Some(pe);pe == cinfo.epoch}")
        s+="""
        let v=old.unwrap_or_default().0;
        save_s(39,&[old.is_some() as u32,v as u32,(v>>32) as u32,cinfo.epoch.0 as u32,(cinfo.epoch.0>>32) as u32],&[(!clean_prev) as u32]);
"""
        return body[:a]+s+body[b:]+"\n"+(base/"slots.rs").read_text()
    simple=src/"simple_inline.rs"
    text=simple.read_text().replace("SimpleItem::EMPTY","SimpleItem::empty_view()")
    a=text.index("lines.push(SimpleLine {")
    b=text.index("});",a)+3
    simple.write_text(text[:a]+"lines.push(SimpleLine::empty_view(n));"+text[b:])
    body=replace(body,"new_one","Self::One([SimpleLine::empty_view(0)])")
    body=replace(body,"last_mut","let rows=self.as_mut_slice();let i=flex_k::fx_s_last(rows.len() as u32).unwrap();&mut rows[i as usize]")
    return body+"\n"+(base/"adapter/slots.rs").read_text()
