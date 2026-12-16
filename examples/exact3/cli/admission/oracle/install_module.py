def install(oracle,path):
    source=path.read_text()
    prefix=source[:source.index('pub fn run(')]
    path.write_text(prefix+(oracle/'adapter/loan.rs').read_text()+'\n'+(oracle/'adapter/module.rs').read_text())
