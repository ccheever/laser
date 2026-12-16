import ascii as glyph
from replay import *
import integrate, probe, mutate, wire, differential

def main():
    file=root/'evidence.json'
    report=json.loads(file.read_text())
    version=run([laser,'--version']).strip()
    assert 'git='+report['compiler'] in version
    assert [(e['path'],e['status']) for e in report['native']['entries']]==[('exercise.lsrk','complete')]
    report['version']=version
    report['base']=stage()
    report['owners']=owners()
    mutate.owner_test()
    report['generated_owners']={n:mutate.generated(n,1000000) for n in ['flow','fonts']}
    integrate.reset()
    stock=integrate.results('stock')
    report['styled_vectors']=len(probe.capture())
    report['cache_observations']=probe.cache_capture()
    report['adapter_width']=differential.adapter_width()
    report['generated_styled']=differential.paired('paired',1000000)
    report['generated_cache']=differential.paired('window',1000000)
    report['bucket_guards']=check('bucket_probe',providers()+library('cache')+library('bucket')+(root/'oracle/bucket_private.lsrk').read_text())
    wire.capture_wire()
    report['generated_records']=wire.records(1000000)
    report['wire']=check('wire',tier_source()+wire.wire_tests())
    if sys.platform=='darwin': tier=integrate.tier('stock')
    report['portable']=check('compare',portable()+cases())
    rows=(root/'oracle/glyphs.txt').read_text()
    if sys.platform=='darwin':
        rows=glyph.swift()
        report['swift']='AppKit'
    else:
        report['swift']='AppKit not run, replay recorded Mac glyphs'
    samples,report['ascii_observations']=glyph.replay(rows)
    report['ascii']=check('ascii_test',glyph.code()+samples+''.join(glyph.sources()))
    report['generated']=glyph.million()
    report['integrated']=integrate.integrated(stock)
    if sys.platform=='darwin':report['tier']=integrate.compare_tier(tier)
    else:report['tier']='CoreText not run'
    report['commands']+=commands
    file.write_text(json.dumps(report,indent=2)+'\n')
    print(report['portable'],report['ascii'],flush=True)
if __name__=='__main__':main()
