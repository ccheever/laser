from integrate import install,suite
install(False)
suite('linked',['--test','mode_pins','--','--include-ignored','--test-threads=1'])
suite('linked-census',['--lib','mode_census_tests','--','--nocapture'])
