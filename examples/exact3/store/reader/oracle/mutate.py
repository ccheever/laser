import pathlib,subprocess,os,sys
src=pathlib.Path(sys.argv[1])
for row in open(sys.argv[2]):
 old,new=row.rstrip('\n').split('\t')
 assert old in src.read_text(),old
 mutant=src.with_name('mut_'+src.name)
 mutant.write_text(src.read_text().replace(old,new,1))
 p=subprocess.run([os.environ['LASER'],'test',mutant],capture_output=True,text=True)
 assert p.returncode and 'FAIL test_' in p.stdout+p.stderr,(old,p.stdout[:300],p.stderr[:300])
 print('mutation refused',old)
