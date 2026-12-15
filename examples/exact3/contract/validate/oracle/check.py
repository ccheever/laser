from pathlib import Path
import json, os, platform, re, shutil, subprocess
root=Path.cwd()
p=root.name
tree=Path(os.environ['RUST_TREE'])
d=Path(os.environ['CARGO_TARGET_DIR'])/('port-'+p)
d.mkdir(parents=True,exist_ok=True)
stock=d/'stock'
if not stock.exists():shutil.copytree(tree,stock,symlinks=True)
crate=stock/'contract'/p
examples=crate/'examples'
examples.mkdir(exist_ok=True)
test=next((crate/'tests').glob('*.rs')).read_text()
if p=='validate':
    (examples/'fixture.rs').write_text(test.split('#[test]')[0].replace('//!','//'))
    files=['report']
else:
    (examples/'fixture.txt').write_text(test.split('let bounded = r#"')[1].split('"#;')[0])
    files=['vendor/base/002/text','vendor/base/002/digest','key']
shutil.copy(root/'oracle/main.rs',examples/'harvest.rs')
report=dict(host=platform.platform(),compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],commands=[])
def run(*cmd,cwd=d):
    x=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,text=True,check=True)
    report['commands'].append(' '.join(cmd).replace(os.environ['LASER'],'$LASER'))
    return x.stdout
v=run('cargo','run','--offline','--locked','--example','harvest','-p','contract-'+p,cwd=stock)
(root/'oracle/vectors.txt').write_text(v)
src='\n'.join((root/(f+'.lsrk')).read_text() for f in files)
(d/'lib.lsrk').write_text(src)
laser=os.environ['LASER']
print(run(laser,'verify','lib.lsrk','--lean')[:300])
for i,line in enumerate(v.splitlines()):
    src+=f'\npub fn test_vector_{i}() -> bool:\n\tfacets no_gc, fuel\n'
    if p=='validate':
        k,a,b=line.split()
        src+=f'\treturn vl_report(kind: {k}, all: false)=={a} and vl_report(kind: {k}, all: true)=={b}\n'
    else:
        s,h=line.split('\t')
        src+=f'''	var buf: FixedArray[u8, 64]=fixed_new()
	if not cc_key(text: b{json.dumps(s)}, edit dst: buf.as_mut_slice()): return false
	let expected=b"{h}"
	for j in 0..<64:
		if buf.at(j)!=expected.at(j): return false
	return true
'''
(d/'vectors.lsrk').write_text(src)
report['replay']=run(laser,'test','vectors.lsrk')
print(report['replay'])
(root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
