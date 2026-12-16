// Hand cases from the independent audit. Use poisoned destinations to
// distinguish an unwritten word from a valid index zero.
export function audit(call, assert) {
    const u=(...xs)=>new Uint32Array(xs), b=s=>Buffer.from(s)
    const raw=xs=>b(u(...xs).buffer)
    for(const xs of [['Z','','İ-transaction-amounpasswordzCC-\t'],['z','c','b','a','c','a',''],['a','aa','a\0','é','e','a']]){
        const offsets=[]
        let n=0
        for(const x of xs){ offsets.push(n,b(x).length); n+=b(x).length }
        const expected=[...new Set(xs)].sort((x,y)=>Buffer.compare(b(x),b(y))).map(x=>xs.indexOf(x))
        const args=[b(xs.join('')),u(...offsets)]
        const len=4*expected.length
        const out=call('derives_inputs',args,len,'words',Buffer.alloc(len,0xbd))
        assert.equal(out.n,expected.length)
        assert.deepEqual(out.data,raw(expected))
        assert.equal(call('derives_inputs',args,len-4,'words').n,-1)
    }
    for (const [op,field] of [[8,'value'],[43,'pending'],[44,'pending'],[45,'failed'],[50,'failure'],[51,'failure'],[52,'failure']]){
        for(const id of [0,10,4294967295]){
            const owner=[44,51,52].includes(op)?'mutations':'resources'
            const expected=owner+'['+id+'].'+field
            const args=[op,id,0]
            const r=call('derives_resource',args,expected.length)
            assert.equal(r.n,expected.length)
            assert.equal(r.data.toString(),expected)
            assert.equal(call('derives_resource',args,expected.length-1).n,-1)
        }
    }
    for (const op of [7,9,42,46,49,53]) assert.equal(call('derives_resource',[op,0,0],32).n,-3)
    for(const address of [0,1]){
        for(const op of [10,11,47]){
            const graph=u(1,1,1,3,61,0,0,1,0,op,0,1,2,0,62,0,0,0,0)
            for(const seed of [1,2]){
                const tracks=address?op!==47 && seed===2:seed===1
                const r=call('visit_writes',[address,4,graph,u(),u(seed)],3)
                assert.equal(r.n,1+Number(tracks))
                assert.deepEqual(r.data,Buffer.from([+tracks,+(seed===1),+(seed===2)]))
            }
        }
    }
    for(const [kinds,rows,text,credential,first,mask] of [
        [[1],[0,2,0,0],'',0,0,[1]],
        [[2],[0,2,0,0],'',0,1,[0]],
        [[2],[0,3,0,0],'',0,0,[1]],
        [[5],[0,2,0,0],'',1,1,[0]],
        [[5],[0,3,0,0],'',1,1,[0]],
        [[5],[0,0,0,8],'PASSWORD',1,0,[1]],
        [[1],[0,0,0,8],'password',1,1,[0]],
        [[2],[0,0,0,8],'password',0,1,[0]],
        [[0,1,2,3],[0,3,0,0,2,3,0,0,1,0,0,8,3,2,0,0],'password',0,1,[0,1,1,1]]
    ]){
        const r=call('derives_first_sensitive',[Buffer.from(kinds),u(...rows),b(text),credential],kinds.length,'i64',Buffer.alloc(kinds.length,0xaa))
        assert.equal(r.n,first)
        assert.deepEqual(r.data,Buffer.from(mask))
    }
    const invalid=Buffer.from([255])
    for(const a of [[invalid,1,1,-2],[b('x'),2,0,-3],[b('x'),0,2,-3]])
        assert.equal(call('derives_field',a.slice(0,-1),0,'i32').n,a[3])
    for(const a of [[2,0],[0,2],[255,255]])assert.equal(call('derive_emit',a,512).n,-3)
    assert.equal(call('derives_call',[1,1,0,0,invalid],50).n,-2)
    const sinks=u(2,1,2,4,0,2,1,2,3,0,2,1,2,3,0)
    const sorted=call('derives_sinks',[sinks,b([1])],8,'words')
    assert.equal(sorted.n,2)
    assert.equal(sorted.data.readUInt32LE(4),0)
}
