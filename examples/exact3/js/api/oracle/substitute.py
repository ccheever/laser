"""Inject Rust-result faults into the audit executable only, after integration.

Select exactly one fault per process. Keep the affected K call live and alter
its result. Returning the stock answer masks the change and must be detected.
"""
def body(text, name):
    decl = re.search(r'(?m)^( *)[^\n;{}]*\bfn '+name+r'\b[^;{}]*\{',text)
    assert decl, name
    start = decl.end()
    end = re.search(r'(?m)^'+decl[1]+r'\}',text[start:]).start()+start
    return start,end,text[start:end]

def splice(text,before,after):
    assert text.count(before)==1, before
    return text.replace(before,after)

def selected(method):
    return 'std::env::var("STOCK_ENTRY").as_deref()==Ok("'+method+'")'

def substitute(path, methods):
    text = path.read_text()
    stock = (rust/'js'/name/'src'/path.name).read_text()
    if short=='jp':
        # Keep the original provider definitions and use the adapter's filter type.
        extra = stock[stock.index('extern crate'):stock.index('/// Pruning specification')]
        extra += stock[stock.index('fn expand_locale_closure'):]
        text += '\n'+extra.replace('pub fn pack_', 'fn stock_pack_')
    if short=='jc':
        # A stock catalogue has different storage. Keep it only in the audit
        # executable and exercise it with the same options and comparisons.
        extra = stock[stock.index('use exact_js'):stock.index('#[derive')]
        extra += stock[stock.index('pub struct CollatorCatalogue'):stock.index('#[cfg(test)]')]
        text += '\n'+extra.replace('use std::cmp::Ordering;', '').replace('CollatorCatalogue','Stock')
        text = splice(text,'blob: Box<[u8]>,','stock: Stock, blob: Box<[u8]>,')
        text = splice(text,'blob: bytes.into(),','stock: Stock::from_postcard(bytes)?, blob: bytes.into(),')
        text = splice(text,'if code != 0 {',f'''if {selected("from_postcard")} {{
            return Ok(Self {{ stock: Stock::from_postcard(bytes)?, blob: Box::default(), table: Box::default(),
                session: s.into() }});
        }}
        if code != 0 {{''')
    if short=='ja' and path.name=='lib.rs':
        # Retain the stock replacement counter and successful answer publication.
        text = splice(text,'factory: F,\n    engine:', 'replacements: u64,\n    factory: F,\n    engine:')
        text = splice(text,'            factory,','            replacements: 0, factory,')
        text = splice(text,'Ok(vm) => self.engine = Some(vm),',
                      'Ok(vm) => { self.engine = Some(vm); self.replacements += 1; },')
        text = splice(text,'let engine = factory(&read_config(&mut s)?);',f'''
            let projected = read_config(&mut s)?;
            let engine = if {selected("new")} {{factory(&config)}} else {{factory(&projected)}};''')
        success = stock.split('Ok(outcome) => {')[1].split('Reply::Called(Ok(outcome.value_bytes))')[0]
        text = splice(text,'let reply = match &record.fault {',f'''
            if {selected("answer")} {{
                let outcome = outcome.ok_or_else(binding_fault)?;
                {success}
                return Ok(Reply::Called(Ok(outcome.value_bytes)));
            }}
            let reply = match &record.fault {{''')
    for method in methods:
        start,end,original = body(text,method)
        guard = f'if std::env::var("SKIP_ENTRY").as_deref()==Ok("{method}") {{return {cases[method][1]};}}'
        text = text[:start]+guard+text[start:]
        if method in ('new','answer','from_postcard'): continue
        discard = 'let _ = (|| {'+original+'})();'
        if short=='jp':
            value = 'stock_pack_base(f)' if method=='pack_base' else 'stock_pack_collator(locales)'
        elif short=='jc' and method!='default':
            value = 'self.stock.'+method+('' if method=='compare' else '()')
            if method=='compare':
                value+='(locale_tag, options, a, b)'
                guard=f'''if {selected("cache_len")} || {selected("formatter_builds")} {{
                    let _ = {value};
                }}'''
            else: guard=''
            discard=guard+f'if {selected("from_postcard")} {{return {value};}} if {selected(method)} {{'+discard
            text=text[:start]+discard+'return '+value+';}'+text[start:]
            continue
        else:
            value = '{'+body(stock,method)[2]+'}'
            if method=='decode_arg_list': value=value.replace('args_bytes','data')
            if method=='global_access': value=value.replace('global_name','name')
            if method=='fmt': discard='let _ = self.render(1, "");'
        inject = f'if {selected(method)} {{ {discard} return {value}; }}'
        text=text[:start]+inject+text[start:]
    path.write_text(text)
