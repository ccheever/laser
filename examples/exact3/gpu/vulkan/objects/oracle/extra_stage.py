def stage(crate):
    source = Path("oracle/case.in").read_text()
    for path in ["resources","legacy","ffi/transient","ffi/resources","ffi/render_pass"]:
        text = (crate/"src"/(path+".rs")).read_text()
        source = source.replace("// include "+path+"\n",text.replace("//!","//")+"\n")
    return source
