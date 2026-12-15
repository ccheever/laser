export function boundaries(call,assert){
    const u=(...x)=>new Uint32Array(x)
    const wide=(...x)=>new BigUint64Array(x.map(BigInt))
    const d=(name,args,n)=>assert.equal(call('derives_'+name,args,0,'i32').n,n,name)
    const bits=n=>new BigUint64Array(new Float64Array([n]).buffer)[0]
    for(const [n,ok] of [[0,1],[-0,1],[65536,1],[65537,0],[1.5,0],[-1,0],[NaN,0],[Infinity,0]]){
        const ops=wide(0,bits(n),0,33,57,1)
        assert.equal(call('derives_range',[ops],0,'scalar').n,ok?-1:-2)
        d('bounded',[0,wide(0,bits(n),0,40,0,0),wide()],ok)
        d('bounded',[0,wide(0,0,0),wide(0,bits(n),0,34,0,0)],ok)
    }
    d('bounded',[0,wide(0,0,0),wide(29,0,0,0,0,0,34,0,0)],0)
    d('bounded',[0,wide(0,0,0),wide(29,0,0,61,0,0,0,0,0,34,0,0)],1)
    for(const [mode,flags,ops,v] of [[0,0,[14,2,0],0],[0,1,[14,2,0],1],[1,16,[28,0,0],1],[2,0,[33,49,1],1],[4,0,[33,59,1],1],[3,0,[6,0,0],0],[3,0,[10,0,0],1],[5,0,[31,0,0],1]])d('checks',[mode,flags,wide(...ops)],v)
    for(const [f,n] of [[64,1],[65,0],[576,0]]){
        d('flat',[f,Buffer.from([9]),u(0,0,8),u()],n)
    }
    for(const [f,c,n] of [[256,1,1],[256,0,0],[384,1,0]])d('enabled',[f,c],n)
    const flags=Buffer.from([9,10,11])
    const rows=u(1,0,1,5,1,1,3,5,1,2,2,11)
    const a=call('derives_leaves',[64,flags,u(0,0,8),u(),rows],3)
    assert.equal(a.n,2)
    assert.deepEqual(a.data,Buffer.from([0,1,1]))
    for(const [flags,want] of [[0,"d12('')"],[1,"d12(k,a,b)"],[3,"d12(k,items.slice(2))"],[7,"d12(k,items.slice(2),indices.slice(2))"],[8,"d12()"],[16,"pageView(resources[2],3).value"]]){
        const args=[12,flags,2,3,Buffer.from('a,b')]
        const r=call('derives_call',args,want.length)
        assert.equal(r.n,want.length)
        assert.equal(r.data.toString(),want)
        assert.equal(call('derives_call',args,want.length-1).n,-1)
    }
    const b=s=>Buffer.from(s)
    d('checks',[1,0,wide(28,0,0)],0)
    const def="function d9(k){return derived(9,k,[s0],()=>($work.derives[9]=($work.derives[9]||0)+1,finite(s0,\"total\")));}"
    const args=[9,96,b(''),b('s0'),b('"total"'),b('[s0]'),u()]
    assert.equal(call('derives_definition',args,def.length).data.toString(),def)
    assert.equal(call('derives_definition',args,def.length-1).n,-1)
    const hook='event attachment needs exactly one "if(old&&old.value!==value)" hook; restore the DOM attachment seam'
    assert.equal(call('derives_hook_error',[37],hook.length).data.toString(),hook)
    const graph=u(1,1,1,1,61,0,0,1,0,41,0,1,0,0,62,0,0,0,0)
    assert.equal(call('visit_writes',[0,2,graph,u(),u()],1).n,-3)
    const row=call('derives_leaves',[0,flags,u(0,1,0),u(0,0,1),rows],3)
    assert.equal(row.n,1)
    assert.deepEqual(row.data,Buffer.from([1,0,0]))
    const translated=call('derives_indices',[Buffer.from([0,1]),u(0,1,2),u(1)],4,'words')
    assert.equal(translated.n,1)
    assert.equal(translated.data.readUInt32LE(),0)
    assert.equal(call('derives_excluded_indices',[u(0,1),Buffer.from([1,1])],4,'words').n,-1)
    const read=[b('idabid'),u(0,2,2,2,4,2)]
    const sorted=call('derives_inputs',read,12,'words')
    assert.equal(sorted.n,2)
    assert.equal(sorted.data.readUInt32LE(),1)
    assert.equal(sorted.data.readUInt32LE(4),0)
    assert.equal(call('derives_inputs',read,4,'words').n,-1)
    assert.equal(call('derives_inputs',[b('a'),u(1,2)],4,'words').n,-3)
    assert.equal(call('derives_inputs',[Buffer.from([255]),u(0,1)],4,'words').n,-2)
    d('input',[2,1,2,1,0,0,0],0)
    d('input',[0,0,0,0,1,0,0],1)
    d('input',[0,0,0,0,0,1,0],1)
    d('input',[0,0,0,0,0,0,1],1)
    const asc=call('derives_inputs',[b('abcd'),u(0,2,2,2)],8,'words')
    assert.equal(asc.data.readUInt32LE(),0)
    assert.equal(asc.data.readUInt32LE(4),1)
    d('input',[3,1,2,1,0,0,0],1)
    d('input',[2,0,0,0,0,0,0],2)
    const write=call('derives_writes',[u(41,0,34,3,41,1,41,0),u(0,1,2,2,3,1),1],4)
    assert.equal(write.n,3)
    assert.deepEqual(write.data,Buffer.from([1,0,1,1]))
    d('disjoint',[4,u(1,2),u(0,3,4)],1)
    d('disjoint',[4,u(1,4),u()],0)
    d('disjoint',[4,u(1,2),u(2)],0)
    const union=[Buffer.from([0,1,0,1]),u(3,1,3,2,4),u(0,1,2,3)]
    const pos=call('derives_leaf_reads',union,8,'words')
    assert.equal(pos.n,2)
    assert.deepEqual(pos.data,Buffer.from(u(1,3).buffer))
    assert.equal(call('derives_leaf_reads',union,4,'words').n,-1)
    assert.equal(call('derives_leaf_reads',[union[0],union[1],u(0,1,2)],8,'words').n,-3)
}
