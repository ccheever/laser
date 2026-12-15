rust('harvest',root/'oracle/harvest.rs')
vectors=run('./harvest',quiet=True)
record=Path('oracle/vectors.txt')
if sys.argv[1:]==['record']: record.write_text(vectors)
assert vectors==record.read_text(), 'pinned oracle changed'
data['vectors_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
replay(vectors)
