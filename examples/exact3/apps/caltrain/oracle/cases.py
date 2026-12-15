rust('harvest',root/'oracle/harvest.rs')
vectors=run('./harvest',quiet=True)
record=Path('oracle/vectors.txt')
if sys.argv[1:]==['record']: record.write_text(vectors)
assert vectors==record.read_text(), 'pinned oracle changed'
data['vectors_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
replay(vectors+Path("oracle/test.lsrk").read_text())
assert (work/'adapter.contract').read_bytes()==(src/'app.contract').read_bytes()
exec(Path('oracle/data.py').read_text())
controls()
libs['reference']=libs.pop('caltrain')
deps=deps.replace('caltrain ','reference ')
rust('libcaltrain.rlib',root/'oracle/adapter/lib.rs',['--crate-name','caltrain','--crate-type=rlib','--cfg','differential','-Cmetadata=k_app'])
libs['caltrain']=str(work/'libcaltrain.rlib')
deps+=' caltrain'
rust('suite',src/'tests/app.rs',['--test'],True)
result=run('./suite')
data['rung3']['adapter']=int(re.search(r'ok. (\d+) passed',result)[1])
# Run the same end-to-end tests again with no reference app linked. The
# preceding comparison tests every platform measurement as it is made.
data['rung3']['differential']=data['rung3']['adapter']
deps=deps.replace('reference ','').removesuffix(' caltrain')
rust('libcaltrain.rlib',root/'oracle/adapter/lib.rs',
     ['--crate-name','caltrain','--crate-type=rlib','-Cmetadata=k_only'])
deps+=' caltrain'
rust('only',src/'tests/app.rs',['--test'],True)
result=run('./only')
data['rung3']['adapter']=int(re.search(r'ok. (\d+) passed',result)[1])
assert data['rung3']['adapter']==data['rung3']['differential']==data['rust_tests']

for entry in ('cal_source','cal_input','cal_measure','cal_start','cal_step'):
    reject(entry,'only','--nocapture','--test-threads=1')
