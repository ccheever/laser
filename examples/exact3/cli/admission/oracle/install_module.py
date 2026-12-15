def install(oracle,path):
    source=path.read_text()
    prefix=source[:source.index('pub fn run(')]
    path.write_text(prefix+(oracle/'adapter/module.rs').read_text())
