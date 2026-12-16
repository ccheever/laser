import os, sys

def graph(ctx):
    sys.path.insert(1,str(ctx.parent/"oracle"))
    os.chdir(ctx.parent)
    try:
        import combined
        source,paths=combined.graph(["controls","diagnostics","selection","haptics","devices","admission","access"])
        ctx.report["joined_files"]=len(paths)
        return source
    finally: os.chdir(ctx.root)

def archive(ctx):
    import re
    source=graph(ctx)
    sys.path.insert(1,str(ctx.parent/"haptics/oracle"))
    os.chdir(ctx.parent/"haptics")
    try:
        from integrate import stamp
        extra=re.sub(r'^fn ast_eq\b[^\n]*(?:\n\t[^\n]*)*','',stamp(),flags=re.M)
    finally: os.chdir(ctx.root)
    source+="\n"+extra+"\n"+(ctx.parent/"admission/oracle/adapter/dependencies.lsrk").read_text()
    ctx.build(source,"apple_join","at")
