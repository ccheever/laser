import json,shutil
def reference(tree,work):
    build=tree/'apple/tool/src/build'
    account=(build/'account_origin.rs').read_text()
    product=(build/'origin_product.rs').read_text()
    def function(source,name):
        start=source.index('fn '+name+'(')
        return source[start:source.index('\n}',start)+2]
    def predicate(source,begin):
        start=source.index(begin)
        return source[start:source.index('\n    {',start)]
    def between(source,begin,end):
        start=source.index(begin)
        return source[start:source.index(end,start)]
    # Keep the Rust predicates and replacement expressions byte-for-byte.
    bodies=[function(account,'record'),
            function((tree/'contract/cli/src/edits.rs').read_text(),'span_byte_range'),
            function((build/'archive_recipes.rs').read_text(),'catalogue_flags'),
            'fn invalid_id(identifier:&str)->bool{'+predicate(account,'identifier.is_empty()')+'}',
            'fn invalid_probe(name:&str)->bool{'+predicate(product,'name.is_empty()')+'}',
            'fn appkit(reg_swift:&str)->String{'+between(product,'let reg_swift = reg_swift','    Ok((archive_path')+'reg_swift}',
            'const HOOKS:&str=include_str!("Hooks.swift");',
            *[line for line in account.splitlines() if line.startswith(('const EXAMPLE:', 'const REGISTRY:'))],
            function(account,'hooks'),
            'fn registry(swift:&mut String,record:&str){'+between(account,'let mut registry = false;', '    let unit = root()')+'}']
    shutil.copyfile(tree/'apple/account-origin/swift/Hooks.swift',work/'Hooks.swift')
    adapter=open('oracle/adapter/account.rs').read()
    bodies.append(function(adapter,'fragmented'))
    (work/'reference.rs').write_text('\n'.join(bodies))

def stress(run,root,tree,work,count=1_000_000):
    reference(tree,work)
    shutil.copyfile(root/'oracle/generated.rs',work/'generated.rs')
    run(['rustc','--edition=2021','-O','-Awarnings','generated.rs','-L','native=.','-l','static=origin'])
    data=json.loads(run(['./generated',count]))
    assert data['cases_per_query']==count
    return data
