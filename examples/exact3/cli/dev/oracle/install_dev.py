"""Install the command and preserve the embedded Rust test module."""
def install(oracle,path):
    from runpy import run_path
    device=run_path(str(oracle/'devices.py'))['module'](oracle)
    whole=path.read_text()
    def adapter(name):
        return (oracle/'adapter'/(name+'.rs')).read_text()+'\n'
    header=whole[:whole.index('pub fn run(')]
    header=header.replace('interactive::{self, HumanSimulator, Selection}', 'interactive::{HumanSimulator, Selection}')
    tests=whole[whole.index('#[cfg(test)]\nmod dev_tests'):]
    path.write_text(header+device+adapter('command')+adapter('simulator')+adapter('runners')+tests)
