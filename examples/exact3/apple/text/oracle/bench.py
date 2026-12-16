from build import *

def bench():
    source=(Path(os.environ['RUST_TREE'])/'apple/src/text.rs').read_text()
    offer=source.split('let width = match r.width {')[1].split('};')[0].replace('p.white_space','white')
    (work/'bench.rs').write_text((root/'oracle/bench.rs').read_text().replace('/* OFFER */',offer))
    run(['rustc','--edition=2021','-O','bench.rs','-Lnative=.','-lstatic=apple_text','-o','bench'])
    pairs=[]
    for i in range(6):
        pair={}
        for mode in (['rust','k'] if i%2==0 else ['k','rust']):
            p=subprocess.run(['/usr/bin/time','-l' if sys.platform=='darwin' else '-v','./bench',mode],cwd=work,text=True,capture_output=True,check=True)
            ns,checksum=map(int,p.stdout.split())
            if sys.platform=='darwin':rss=int(re.search(r'(\d+)\s+maximum resident set size',p.stderr)[1])
            else:rss=1024*int(re.search(r'Maximum resident set size \(kbytes\): (\d+)',p.stderr)[1])
            pair[mode]=dict(ns=ns,peak_process_bytes=rss,checksum=checksum)
        assert pair['rust']['checksum']==pair['k']['checksum']
        pairs.append(pair)
    result=dict(workload='one million width offers',pairs=pairs,compiler=os.environ['K_PIN'],rustc=run(['rustc','--version']).strip())
    (root/'bench.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result)
if __name__=='__main__':bench()
