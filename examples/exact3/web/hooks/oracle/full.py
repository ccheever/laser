from suites import suite, runtime, work
import json

def check(label):
    env=runtime()
    calls=work/(label+'.calls')
    if label.startswith('adapter'):
        calls.write_text('')
        env['HOOK_CALLS']=str(calls)
    dependent=suite(label+'-dependent','',env,'exact-web-routes-check')
    whole=suite(label+'-web','',env)
    return dict(dependent=dependent,web=whole)
if __name__=='__main__':
    import sys
    check(sys.argv[1])
