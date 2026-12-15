"""Independently account for every captured request, including duplicate calls."""
import collections
import hashlib
import json
import re
import struct
from check import D, pairs
from vectors import packed, minimum, LIMIT

def require(ok, detail):
    if not ok:
        raise SystemExit(str(detail))

manifest=json.loads((D/'manifest.json').read_text())
results=json.loads((D/'pilot-results.json').read_text())
require(len(results)==len(manifest['shards'])>0,'missing shard')
tests=set(re.findall(r'^test (\S+) \.\.\. ok$',(D/'run-2-1.log').read_text(),re.M))
# Document calls run on unnamed scoped workers.
tests.remove("this_repositorys_own_documents_hold_the_invariants")
tests.add("documents")
actual=collections.Counter()
batches=0
for shard,result in zip(manifest['shards'],results):
    src=(D/shard['file']).read_bytes()
    require(hashlib.sha256(src).hexdigest()==shard['sha256']==result['sha256'],shard)
    require(result['exit']==0 and result['passed']==shard['tests'],result)
    literals=re.findall(rb'md_replay\(data: b"([^"]*)"',src)
    require(len(literals)==shard['tests'],shard)
    batches+=len(literals)
    for literal in literals:
        blob=bytes.fromhex(literal.replace(b'\\x',b'').decode())
        pos=0
        while pos<len(blob):
            size=36+sum(struct.unpack_from('<5I',blob,pos+16))
            require(pos+size<=len(blob),'truncated literal')
            actual[blob[pos:pos+size]]+=1
            pos+=size
require(batches==manifest['tests'],'wrong number of test functions')
seen=set()
sizes=collections.Counter()
operations=set()
with (D/'vectors.bin').open('rb') as stream:
    for row,alt in pairs():
        seen.add(row[4].decode())
        full=packed(row)
        require(stream.read(len(full))==full,'full stream mismatch')
        require((minimum(row)>LIMIT)==bool(alt),'incorrect choice of Pilot witness')
        pilot=alt or row
        require(pilot[0]==row[0] and pilot[4]==row[4] and minimum(pilot)<=LIMIT,row[:5])
        operations.add(row[0])
        actual[packed(pilot)]-=1
        sizes['smaller' if alt else 'original']+=1
    require(not stream.read(1),'extra vector')
require(operations==set(range(43))-{16},'missing operation')
require(tests==seen==set(manifest['cases']),tests^seen)
require(not any(actual.values()),'different requests in Pilot')
require(sizes==manifest['pilot'] and sum(sizes.values())==manifest['total'],sizes)
print('matched',len(seen),'test names,',len(operations),'operations,',batches,'batches,',
      sizes['original'],'original inputs and',sizes['smaller'],'oversized companions')
