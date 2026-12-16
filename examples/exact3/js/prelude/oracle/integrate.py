deps=libraries('exact-js-ibex-compile',release=False,extra=['--profile','integration','--config','profile.integration.inherits="dev"','--config','profile.integration.package."*".opt-level=0','--config','profile.integration.debug=0'])
compile_rs(root/'oracle/adapter/lib.rs',deps,['exact_js_api'],'libprelude_k.rlib',3,
           ['--crate-type=rlib','--crate-name=prelude_k'])
deps['exact_js_prelude']='libprelude_k.rlib'
for test,names,exe in [(seeded,[],'seeded'),(rust/'js/ibex-compile/src/lib.rs',['ibex_compile'],'dependent')]:
    compile_rs(test,deps,['exact_js_prelude','exact_js_api']+names,exe,3,['--test'])
    output=run(3,'./'+exe)
    assert re.search(r'test result: ok. [1-9]',output)
