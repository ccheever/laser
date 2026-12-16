"""Fill selected K declarations from the file in this fault's copy."""
import hashlib,os,re,sys
from pathlib import Path
import subprocess

def declarations(text):
    sites=list(re.finditer(r'(?m)^(?:@\w+\n)*(?:pub )?(?:fn|record|sum|const) (\w+)',text))
    return {m[1]:text[m.start():sites[i+1].start() if i+1<len(sites) else None].rstrip()
            for i,m in enumerate(sites)}

def render(template,text):
    parts=declarations(text)
    return re.sub(r'(?m)^#include (\w+)$',lambda m:parts[m[1]],template)

def main():
    root=Path(os.environ['TMPDIR'])
    path=Path(sys.argv[1])
    src=Path('probe.lsrk')
    src.write_text(render(Path(sys.argv[2]+'.template').read_text(),path.read_text()))
    result=subprocess.run([root/'pilot',src],capture_output=True,text=True)
    if result.returncode==2:
        with (root/(path.name+'.rejected')).open('a') as log:
            print(hashlib.sha256(path.read_bytes()).hexdigest(),result.stderr[:130].replace('\n',' '),file=log)
    elif result.returncode not in (0,1):
        with (root/(path.name+'.invalid')).open('a') as log:
            print(result.returncode,result.stderr,file=log)
    if result.returncode: print(result.stderr[:600],file=sys.stderr)
    sys.exit(result.returncode)
if __name__=='__main__': main()
