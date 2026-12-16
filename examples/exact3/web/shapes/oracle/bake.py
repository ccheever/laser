from pathlib import Path
def bake(s,capture):
    i=s.index('        // Baked rows replace')
    j=s.index('\n    }',i)
    k=s.index('                    let slots = crate::active::access')
    l=s.index('\n                }',k)
    if capture:
        body=s[i:j].replace('&self.readers','&readers').replace('self\n            .readers','readers')
        body=body.replace('answer(plan, reader).is_some()','reader.baked').replace('answer(plan, reader).is_none()','!reader.baked')
        body=body.replace('let live = replies.live && !crate::static_pages::has_static_pages(plan);','events.push(\'N\');let live=enabled&&!pages;')
        body=body.replace('replies.select_reader(site, reader.text);','events.push_str(&format!("{site},"));')
        defer=s[s.index('if !in_each && authored.live',k):l]
        defer=defer.replace('authored.live','live').replace('replies.select_reader(site, text.expr);\n                        continue;', 'return "L".into();')
        defer=defer.replace('!crate::bindings::fixed_slot(plan, slot)','!fixed.contains(&slot)').replace('*mutable_markdown_refusal(site, map, app)','"M"').replace('*refusal(site, &reason, map, app)','"R"')
        defer=defer.replace('crate::static_pages::has_static_pages(plan)','pages').replace('return Err(Box::new(diag));','return format!("E{diag}");').replace('deferred_refusals.insert(site, diag);','format!("D{diag}")')
        s+='\n'+Path('oracle/bake-cases.rs').read_text().replace('// BAKED',body).replace('// DEFER',defer)
    else:
        s=s[:k]+Path('oracle/adapter/defer.rs').read_text()+s[l:i]+Path('oracle/adapter/bake.rs').read_text()+s[j:]
        s=s.replace('content: BTreeMap<usize, BTreeMap<String, Content>>','content: ContentIndex')
        s=s[:s.index("fn field<'a>")]+"""fn projected_field(data: &[u8]) -> (&str, &[u8]) {
    let size = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
    let (text, rest) = data[4..].split_at(size);
    (std::str::from_utf8(text).unwrap(), rest)
}

"""+s[s.index('impl Bake {'):]
        start=s.index('            let Value::List(items)')
        end=s.index('            baked\n                .subjects',start)
        s=s[:start]+Path('oracle/adapter/project.rs').read_text()+s[end:]
        start=s.index('        self.content\n            .get(&site)')
        end=s.index('            .map(Some)',start)
        s=s[:start]+'        self.content.get(site,text)\n'+s[end:]
        s+='\n'+Path('oracle/adapter/cache.rs').read_text()
        s=s.replace('format!("[{}]", rows.join(","))','crate::shapes_bridge::emit(46,&[0,0],&rows.iter().map(String::as_str).collect::<Vec<_>>())')
        s=s.replace('format!("children:{item}[1]")','crate::shapes_bridge::emit(46,&[1,0],&[&item])')
        s=s.replace('format!("rowMarkdown{region}")','crate::shapes_bridge::emit(46,&[2,region],&[])')
    return s

def authored(s,capture):
    i=s.index('        if prop && !live')
    j=s.index('        let Node::Element',i)
    k=s.index('\n    }',j)
    l=s.index('    let mut candidates = body')
    m=s.index('\n}',l)
    if not capture:
        return s[:i]+Path('oracle/adapter/authored.rs').read_text()+s[k:l]+Path('oracle/adapter/live.rs').read_text()+s[m:]
    check=s[i:j]
    check=check[:check.index('if let Some(derive)')]+'if derived {return Err(derive_refusal("blocks"));}\n        '+check[check.index('if resource &&'):]
    check=check.replace('written_path(list).is_none()','!direct').replace('written_path(key) != Some(var)','!valid')
    check=check.replace('let (node, live_only) = match','match').replace('(node, false)','Ok(false)').replace('(live_row(nodes, var)?, true)','Ok(true)').strip().removesuffix(';')
    cases=Path('oracle/authored-cases.rs').read_text()
    return s+'\n'+cases.replace('// CHECK',check).replace('// LIVE',s[l:m]).replace('// ELEMENT',s[j:k])
