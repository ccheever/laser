from comparison import verdict
def check():
    ok='test good ... ok\n'
    shared=ok+"test bad ... FAILED\n---- bad stdout ----\nthread 'bad' (3) panicked at src/p.rs:1:2:\n"
    info=dict(passed=1,failed=1,ignored=0,exit=101,command='cargo test')
    assert verdict(info,shared,info,shared)['ok']
    nested=shared+'\nfailures:\ntest internal ... ok\n'
    noisy=shared.replace('good ... ok','good ... concat size=32\nok')
    assert verdict(info,noisy,info,nested)['ok']
    prefix=shared.replace(ok,'   Compilingtest good ... ok caltrain-map v0.0.0\n')
    assert verdict(info,prefix,info,nested)['ok']
    assert not verdict(info,prefix.replace('good','changed'),info,nested)['ok']
    assert not verdict(info,noisy.replace('good','changed'),info,nested)['ok']
    for mutant in [shared.replace('bad','other'),shared.replace(':1:2',':2:2'),shared+'error: could not compile',ok]:
        assert not verdict(info,mutant,info,shared)['ok']
    assert not verdict(dict(info,exit=1),shared,info,shared)['ok']
    return True
