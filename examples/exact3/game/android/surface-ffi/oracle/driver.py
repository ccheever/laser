def compile_oracle():
    if not (work/"reference").is_symlink(): (work/"reference").symlink_to(reference/"src")
    shutil.copy(oracle/"host.rs",work)
    run('ar','rcs','libaaudio.a')
    run('rustc','--edition=2021','-O','-Aexplicit_builtin_cfgs_in_flags','--cfg','target_os="android"','host.rs','-L','.','-lstatic=port','-o','probe')
def harvest():
    compile_oracle()
    e['property_inputs']=int(run('./probe'))
def integrated():
    e['android']='Mock NDK only'
def bench():
    compile_oracle()
    print(run('./probe','bench'))
