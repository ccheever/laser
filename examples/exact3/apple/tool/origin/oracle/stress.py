import json,shutil
def reference(tree,work):
    bodies=[]
    for path,fn in [('apple/tool/src/build/account_origin.rs','record'),('contract/cli/src/edits.rs','span_byte_range')]:
        source=(tree/path).read_text()
        start=source.index('fn '+fn+'(')
        bodies.append(source[start:source.index('\n}',start)+2])
    (work/'reference.rs').write_text('\n'.join(bodies))

def stress(run,root,tree,work):
    reference(tree,work)
    shutil.copyfile(root/'oracle/generated.rs',work/'generated.rs')
    run(['rustc','--edition=2021','-O','-Awarnings','generated.rs','-L','native=.','-l','static=origin'])
    return json.loads(run(['./generated']))
