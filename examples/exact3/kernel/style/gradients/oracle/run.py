from pathlib import Path
import sys,os
root=Path(__file__).resolve().parents[2]
here=Path(__file__).resolve().parent
sys.path.insert(0,str(root/'oracle'))
sys.path.insert(1,str(here))

def legacy_tests():
    vectors=[bytes.fromhex(line.split()[1]) for line in (here/'vectors.txt').read_text().splitlines()]
    text=(here/'replay.lsrk').read_text()
    text+='\n'+(here/'render.lsrk').read_text()
    image=text[text.index('fn ks_gt_image('):text.index('fn ks_gt_geometry(')]
    text+='\n'+(here/'reader.lsrk').read_text()+'\n'+image.replace('ks_gt_image(', 'ks_gt_transaction(').replace('ks_gt_layer(', 'ks_gt_reader(')
    call='ks_gt_image(s:,t:,trace:,mask: mode==3,failed: meta!=0)'
    text=text.replace('return '+call,'return '+call+' and '+call.replace('ks_gt_image','ks_gt_transaction'))
    for i in range(0,len(vectors),24):
        raw=b''.join(vectors[i:i+24])
        word=''.join('\\x%02x'%c for c in raw)
        text+=f'\n@export_abi\nfn test_ks_gradients_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_gradients(b"{word}")\n'
    import re
    return text+'\n'+re.sub('^from .* import .*$','',(root/'shared/color_tests.lsrk').read_text(),flags=re.M).replace('pub fn test_', 'fn test_')

def isolated():
    """Recreate the recorded standalone programs from unmodified vendor sources."""
    from focus import focus
    import re,runpy
    def source(files):
        return '\n'.join(re.sub('^from .* import .*$', '', (root/(p+'.lsrk')).read_text(), flags=re.M) for p in files)+'\n'
    base="vendor/base/snapshot/007/"
    body=source([base+"text",base+"libm/integral","types","shared/color","words","ratio","shapes/corner","shapes/outline","roles/platform","roles/role","colors/color_parse","colors/wide"]+["vendor/num/"+n for n in ["records","decimal","writer","lib","digits","text","utf8"]])
    # The standalone units predate the joined ramp. Their mixer is
    # selected from the very same vendor declarations, in vendor order.
    parts=[]
    runpy.run_path(str(root/"shapes/oracle/provider.py"))["providers"](lambda paths: parts.extend(paths) or "")
    marker="\n// shape provider\n"
    body+=focus(source(parts)+marker,marker,"color_interpolation color_mix_tag color_interpolation_css color_mix color_linear_srgb sc_line base_m_f_sin_cos base_hypotf base_m_f_round base_m_f_ceil base_m_f_floor svg_parse_srgb color_srgb8 color_linear_to_srgb color_byte")
    main=source(["gradients/"+p[:-5] for p in (here.parent/'SOURCES.txt').read_text().splitlines() if p not in ('session.lsrk','placement.lsrk')])
    return focus(body+main,main,legacy_tests())

def tests():
    import bridge
    extra=bridge.cases().split('fn ks_gt_record(')[0]
    extra+='\n'+(here/'limits.lsrk').read_text()+'\n'+(here/'placement.lsrk').read_text()
    return legacy_tests().replace('return ks_gt_samples(meta:,s:,t:)', 'return ks_gt_samples(meta:,s:,t:) and ks_gt_session(meta:,s:,t:)')+extra

def code():
    import linked
    return linked.link(tests())

if __name__=='__main__' and sys.argv[1:]==['--joined']:
    sys.argv.pop()
    import check as c, csv, json, sweep, audit
    c.work.mkdir(parents=True,exist_ok=True)
    c.report['compiler_pin']=os.environ['K_PIN']
    src=c.work/'gradient_group.lsrk'
    body=code()
    src.write_text(body+tests())
    positive=json.loads(c.run(c.laser,'test',src,'--json'))
    assert positive['arms']==c.arms and positive['passed']
    groups=sweep.manual(c)
    import guards
    sweeps=audit.collect(c.report['compiler_pin'],guards=guards.check(c,body))
    with (here/'mutations.tsv').open() as stream:
        order=[row[0] for row in csv.reader(stream,delimiter='\t')]
    result=dict(tests=positive['passed'],arms=c.arms,refused=order,groups=groups,sweeps=sweeps)
    result['commands']=c.stage['commands']
    (here.parent/'joined.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result['tests'],len(result['refused']))
elif __name__=='__main__':
    path=Path(os.environ['KMUTATE_ROOT'])/'gradients_replay.lsrk'
    path.write_text(code()+'\n'+tests())
    os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(path),'--json'])
