def install(src,replace,modules,adapter):
    file='migrate_styles.rs'
    replace(file,'pub fn migrate_source','fn inline(', 'styles.rs')
    replace(file,'    fn remove(','    fn node(', 'remove.rs')
    if 'location' in modules:
        replace(file,'fn original_location(','fn manual(', 'location.rs')
    text=(src/file).read_text().replace('use contract_syntax::lex_raw::{scan_raw, RawKind};','')
    a=text.index('fn property_name(')
    text=text[:a]+text[text.index('fn literal(',a):]
    for old,new in [
        ('property_name(&attr.name).starts_with("--")','attr_flags(&attr.name)&3!=0'),
        ('!a.name.starts_with("--") && property_name(&a.name).starts_with("--")','attr_flags(&a.name)&2!=0'),
        ('a.name.starts_with("--")','attr_flags(&a.name)&1!=0'),
        ('''matches!(
                    attr.name.as_str(),
                    "class" | "style" | contract_syntax::ast::STYLE_LIST_ATTR
                )''','attr_flags(&attr.name)&4!=0'),
        ('''let row = property_name(&attr.name);
                if contract_lower::tags::style(row)''','if attr_flags(&attr.name)&8!=0'),
    ]:
        assert text.count(old)==1,old
        text=text.replace(old,new)
    if 'order' in modules:
        text=text[:text.index("fn define<'a>")]+(adapter/'order.rs').read_text()
        text=text.replace('use std::collections::{BTreeMap, BTreeSet};','')
    if 'wire' in modules:
        quote='serde_json::to_string(&value.text).expect("string is JSON")'
        assert text.count(quote)==1
        text=text.replace(quote,'quote_style(&value.text)')+'\n'+(adapter/'quote.rs').read_text()
    (src/file).write_text(text)
