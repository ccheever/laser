def install(src,replace):
    file='migrate_styles.rs'
    replace(file,'pub fn migrate_source','fn inline(', 'styles.rs')
    replace(file,'    fn remove(','    fn node(', 'remove.rs')
    text=(src/file).read_text()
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
    (src/file).write_text(text)
