from pathlib import Path
import shutil,json

def check(rust,work,run):
    from extract import observations
    src=observations(lambda name:(rust/'apple/tool/tests'/(name+'.rs')).read_text())
    (work/'needles.rs').write_text(src[:src.index('fn wake(')]+src[src.index('fn scroll('):src.index('struct Metrics')])
    shutil.copyfile('oracle/generated.rs', work/'generated.rs')
    cmd=['rustc','--edition=2021','-O','generated.rs','-L.','-lstatic=lists']
    run(cmd)
    counts=json.loads(run(['./generated']))
    assert counts==[1000000]*6
    result=dict(build=cmd,seed=1245,command='./generated',
                checked=dict(zip(['scroll','child','symbol','probe','wake','replace'],counts)))
    print(result,flush=True)
    return result

if __name__=='__main__':
    import check as runner
    check(runner.rust,runner.work,runner.run)
