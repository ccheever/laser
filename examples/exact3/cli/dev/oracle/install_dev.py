"""Install the command and preserve the embedded Rust test module."""
def install(oracle,path):
    whole=path.read_text()
    def adapter(name):
        return (oracle/'adapter'/(name+'.rs')).read_text()+'\n'
    header=whole[:whole.index('pub fn run(')]
    runners=whole[whole.index('struct IosRunner'):whole.index('fn installed_for_app(')]
    cleanup=whole[whole.index('fn prune_stale_ios_runs('):whole.index('fn open_browser(')]
    tests=whole[whole.index('#[cfg(test)]\nmod dev_tests'):]
    path.write_text(header+adapter('command')+adapter('simulator')+runners+cleanup+tests)
