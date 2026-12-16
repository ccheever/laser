// Contract boundaries for projected rows, including malformed tables that
// cannot be produced by a checked Rust plan. All lengths are element counts.
export function guards(call, assert) {
    const u=(...a)=>Uint32Array.from(a)
    const w=(...a)=>BigUint64Array.from(a,BigInt)
    const b=(...a)=>Buffer.from(a)
    const str=s=>Buffer.from(s)
    const words=a=>Buffer.from(u(...a).buffer)
    const invoke=(name,...args)=>call('derives_'+name,...args)
    const scalar=(name,args,n)=>assert.equal(invoke(name,args,0,'i32').n,+n,name)
    const status=(name,args,n,size=0,kind='i64')=>assert.equal(invoke(name,args,size,kind).n,n,name)
    const flags=(x,n)=>Array.from({length:n},(_,i)=>x>>i&1)
    const bytes=(name,args,value)=>{
        const dst=str(value)
        const got=invoke(name,args,dst.length)
        assert.equal(got.n,dst.length,name)
        assert.deepEqual(got.data,dst,name)
        if(dst.length)status(name,args,-1,dst.length-1)
    }

    // derive.rs check_read, string_checks, validation_candidate, route reads.
    for(let op=0;op<=61;op++) {
        const trivial=[0,1,2,3,5,10,12,40,47].includes(op)
        const settled=[0,1,2,3,5,7,13,14,40].includes(op)
        const resource=[8,43,44,45,50,51,52,53,56,57,58,59,60].includes(op)
        const args=op===33?Array.from({length:64},(_,i)=>i):[1,2]
        for(const arg of args){
            const ops=w(op,arg,0)
            scalar('checks',[3,0,ops],trivial)
            scalar('checks',[4,0,ops],resource||op===33&&[0,19,31,32,42,43,44,59,60,61].includes(arg))
            scalar('checks',[5,0,ops],op===30||op===31)
            for(const f of [0,1,2,8,12,16,32,64,76,92,127]) {
                const concat=op===28&&!!(f&48)
                const risk=concat||op===32||op===14&&arg>1||!!(f&4)&&!!(f&8)&&(!(f&64)||!!(f&16))
                scalar('checks',[0,f,ops],(!settled||!!(f&3))&&risk)
                scalar('checks',[1,f,ops],concat)
                scalar('checks',[2,f,ops],concat||!!(f&8)||op===33&&[49,57].includes(arg))
            }
        }
    }
    // Vary every column past the first triple, including an early risk
    // that a later literal must not clear.
    for(const [head,tail] of [[[0,0,0],[]],[[1,0,0,0,0,0],[0,0,0]]]){
        for(const [mode,flags,op,arg,check,expected] of [
            [0,0,33,0,1,1],[0,16,33,0,2,1],[0,1,14,2,0,1],[1,32,28,0,0,1],
            [2,0,33,57,0,1],[3,0,29,0,0,0],[4,0,33,42,0,1],[5,0,31,0,0,1]
        ])scalar('checks',[mode,flags,w(...head,op,arg,check,...tail)],expected)
    }
    for(const f of [0,16])for(const check of [0,1,2]){
        scalar('checks',[0,f,w(33,4,check)],check===1||check===2&&f===16)
    }
    for(const op of [0,1,6,7,12,33,40,41])for(const id of [0,1,2,3,57]){
        const ok=[0,6,7,12,40].includes(op)||op===33&&id===2
        status('range',[w(op,id,0,6,8,0,33,57,1)],ok?8:-2,0,'scalar')
        status('range',[w(op,id,0)],op===33&&id===57?-2:-1,0,'scalar')
    }
    for(const [ops,n] of [
        [[0],-3],[[0,0],-3],[[33,57,1],-2],[[6,4294967295,0,33,57,1],4294967295],
        [[6,4294967296,0,33,57,1],-3],[[7,0,0,33,57,0],-2],
        [[6,0,0,33,57,1,0,0,0,33,57,1],-2],[[1,2,0,33,57,1],-2],
    ])status('range',[w(...ops)],n,0,'scalar')
    for(const [m,f,ops] of [[6,0,w()],[0,128,w()],[0,0,w(0)],[0,0,w(0,1)]])scalar('checks',[m,f,ops],-3)
    for(let f=0;f<512;f++){
        const [owner,unsettled,page,indexed,depends,route,,disjoint,candidate]=flags(f,9)
        scalar('validates',[f],!owner&&!unsettled&&!page&&(indexed?depends:!(route&&disjoint)&&candidate))
        if(f<128){
            const a=flags(f,7)
            const [dep,init,numeric,guarded,strings,ranges,failed]=a
            scalar('transaction',a,(dep||init)&&(numeric&&guarded||strings||ranges)&&failed)
        }
    }
    for(const op of [28,29,30,31,32,47,48,49,50]){
        const ok=![29,30,31,48,49].includes(op)
        for(const body of [[op,2,0,0,0,0,34,1,0],[0,0,0,34,1,0,op,2,0]]){
            scalar('bounded',[1,w(0,0,0),w(...body)],ok)
            scalar('bounded',[2,w(0,0,0),w(...body)],true)
        }
    }
    for(const [init,actions,ok] of [
        [[],[],0],[[0],[],0],[[0,0],[],0],[[0,0,0,0],[],0],[[0,0,0],[1],0],
        [[1,0,0],[],0],[[0,0,0,40,0,0,40,1,0],[],1],[[0,0,0,39,0,0],[],0],
        [[0,0,0],[34,1,0],0],[[0,0,0],[1,0,0,34,1,0],0],
        [[0,0,0],[0,0,0,34,1,0,61,0,0,30,0,0],1],
    ])scalar('bounded',[1,w(...init),w(...actions)],ok)
    for(const f of [0,1,2,63,64,128,256])scalar('standalone',[f],f===0)

    // Empty spans exactly at the end, both malformed half-spans and
    // malformed UTF-8 inside a valid enclosing byte sequence.
    bytes('validation',[2,0,u(9,3,1,0),u(),str('x')],';')
    bytes('validation',[2,0,u(0,3,0,0),u(),b()],';')
    bytes('validation',[2,0,u(0,3,1,2,1,0,0,0,2,1,0,1),u(),str('abc')],'bc;a;')
    bytes('validation',[1,0,u(0,1,0,0,1,1,0,0),u(),b()],"d0('');d1('');")
    const ranks=u(3,2,0,0,1,1,0,0,2,0,0,0,9,3,0,0,7,1,0,0,10,2,0,0)
    const rangeEdges=u(4294967295,0,0,0,1,0,0,3,1,3)
    for(const dev of [0,1]){
        const work=name=>dev?'$work.'+name+'=($work.'+name+'||0)+1;':''
        const order=dev?'{'+work('rangeOrder')+'return a-b}':'a-b'
        const source='const ranges={0:[0,3],1:[0,3],4294967295:[0]},validators={0:d3,1:d1,3:d9,4:d7};'
            +'function validateRanges(){const checks=new Set([1,4]);'
            +'for(const i of new Set(edits.map(e=>e[0])))for(const d of ranges[i]??[]){'
            +work('rangeEdges')+'checks.add(d);}for(const d of [...checks].sort((a,b)=>'+order+')){'
            +work('rangeChecks')+"validators[d]('');}}"
        bytes('validation',[0,dev,ranks,rangeEdges,b()],source)
        bytes('validation',[1,dev,ranks,rangeEdges,b()],'validateRanges();')
        bytes('validation',[2,dev,ranks,rangeEdges,b()],';;;')
    }
    for(const [mode,rows,edges,text,n] of [
        [3,[],[],b(),-3],[0,[0],[],b(),-3],[0,[0,0,0],[],b(),-3],[0,[],[0],b(),-3],
        [0,[],[],b(255),-2],[2,[0,4,0,0],[],b(),-3],[2,[1,3,2,0],[],str('a'),-3],
        [2,[1,3,1,1],[],str('a'),-3],[2,[1,3,0,1],[],str('é'),-2],
        [2,[0,3,1,1],[],str('é'),-2],[2,[0,3,0,0],[0,1],b(),-3],
        [0,[0,2,0,0,1,2,0,0,2,3,0,0],[0,3],b(),-3],
        [2,[0,1,0,0],[0,0],b(),-3],[2,[0,2,0,0,1,3,0,0],[0,1,1,0],b(),-3],
        [0,[],[],b(),0],[2,[0,2,0,0],[],b(),0],
    ])status('validation',[mode,0,u(...rows),u(...edges),text],n,256)
    status('project',[b(255),u()],-2)
    status('project',[str('nav'),u(33)],-3)
    bytes('project',[str('nav'),u(33,15)],'nav')
    bytes('project',[str('nav'),u(33,16,12,123,12,4,40,0,12,5)],'routeTop()?.[123]?.[4]')
    bytes('project',[str('navx'),u(33,16)],'navx')
    bytes('project',[str('s'),u(12,4294967295)],'s?.[4294967295]')
    for(const f of [31,32,255]) {
        status('call',[1,f,0,0,b()],f===31?-1:-3)
    }
    bytes('call',[0,1,0,0,b()],'d0(k)')
    bytes('call',[0,1,0,0,str('a')],'d0(k,a)')
    for(const params of ['', 'x']){
        bytes('definition',[1,25,str(params),str('x'),b(),b(),u()],
              'function d1(k'+(params?',x':'')+'){return x;}')
    }
    bytes('call',[1,7,32,0,b()],'d1(k,items.slice(32),indices.slice(32))')
    for(const f of [127,128,255])status('definition',[0,f,b(),b(),b(),b(),u()],f===127?-1:-3)
    for(let i=0;i<4;i++){
        const values=[b(),b(),b(),b()]
        values[i]=b(255)
        status('definition',[0,0,...values,u()],-2)
    }
    for(const p of [0,1])for(const c of [0,1])for(const op of [32,33,34])for(const id of [1,2,3])
        scalar('length',[p,c,op,id],p&&!c&&op===33&&id===2)
    for(const [r,f] of [[0,0],[12,4294967294],[4294967295,4294967295]]){
        bytes('view',[r,f],'pageView(resources['+r+'],'+(f===4294967295?-1:f)+')')
        bytes('parameter',[r],'$p['+r+']')
    }
    for(const id of [2,3,4,5,6])for(let f=0;f<16;f++){
        const [component,page,cond,lazy]=flags(f,4)
        scalar('input',[id,3,2,component,page,cond,lazy],component&&[3,4].includes(id)?0:f?1:2)
    }
    for(const [spans,text,n] of [
        [[],b(),0],[[0],b(),-3],[[2,0],str('s'),-3],[[1,1],str('x'),-3],
        [[0,1],str('é'),-2],[[1,1],str('é'),-2],[[1,0],str('x'),1],
    ])status('inputs',[text,u(...spans)],n,4,'words')
    for(const read of [[],[0],[1,4,7],[1,6],[2,5]])for(const write of [[],[0],[1,4],[2,6,7]]){
        scalar('disjoint',[5,u(...read),u(...write)],read.every(x=>x!==5&&!write.includes(x)))
    }
    for(const [facts,mutations,start,n] of [
        [[],[],0,0],[[],[],1,-3],[[0],[],0,-3],[[34,0],[],2,-3],[[],[0],0,-3],
        [[41,0],[],1,-3],[[34,3],[],1,-3],[[41,0],[0,2,0],1,-3],
        [[41,0],[0,1,1],1,-3],[[41,0],[3,0,0],1,-3],[[41,0],[0,1,0],1,1],
        [[33,1,34,1,34,1,40,2],[],4,1],
    ])status('writes',[u(...facts),u(...mutations),start],n,3)
    const writes=invoke('writes',[u(41,0,41,1,34,0,41,1,34,2,41,0),u(1,2,2,3,4,2),2],5,'i64',Buffer.alloc(5,255))
    assert.equal(writes.n,4)
    assert.deepEqual(writes.data,b(1,1,1,1,0))
    for(const [op,buckets,initial,n] of [
        [2,1,[0,0,0,0,0,0],-3],[0,0,[0,0,0],-3],[0,1,[0,0],-3],
        [1,1,[0,0,0,0,0,0],0],[1,1,[1,0,0,0,0,0],-3],
        [1,1,[1,0,0,1,5,5,5,5],0],[1,1,[1,0,0,1,5,5,5,6],-3]
    ])assert.equal(invoke('pending',[op,buckets,1,2],4*initial.length,'words',words(initial)).n,n)
    status('writes',[u(41,3),u(0,0,0,1,0,0),1],-3,4)
    status('writes',[u(41,2),u(0,0,0,1,0,0),1],-3,4)
    status('writes',[u(41,0,34,0),u(0,2,1),1],-3,4)
    status('writes',[u(41,0,34,0),u(0,1,2),1],-3,4)
    status('writes',[u(41,0,34,0),u(0,2,0),1],1,4)
    status('writes',[u(41,0,34,1,34,2),u(0,2,1),1],2,4)
    for(const [op,buckets,initial,n] of [
        [0,1,[0,0,0],-3],[0,2,[0,0,0,0,0,0,0,0],-3],
        [0,1,[0,0,0,0,0,0],-1],[0,1,[1,0,0,0,0,0,0],-3],
        [0,1,[1,0,0,0,0,0,0,0],-1],[0,1,[2,0,0,0,0,0,0,0],-3],
    ])assert.equal(invoke('pending',[op,buckets,1,2],4*initial.length,'words',words(initial)).n,n)
    // Exact caller-owned table including hash placement, collision wrap,
    // nonzero offset, duplicate draining and the last successful position.
    const pending=(before,op,x,y,n,after)=>{
        const r=invoke('pending',[op,3,x,y],4*before.length,'words',words(before))
        assert.equal(r.n,n)
        assert.deepEqual(r.data,words(after))
    }
    const empty=[0,0,0,0,0,0,0,0,0,0,0,0,0,0]
    const one=[1,0,0,0,0,0,0,0,0,0,0,0,1,1]
    pending(empty,0,1,1,0,one)
    const pop=[0,1,1,0,0,0,0,0,0,1,1,1,1,1]
    pending(one,1,0,0,1,pop)
    pending([1,...pop.slice(1)],1,0,0,0,pop)
    const two=[1,1,1,0,0,0,0,0,0,1,1,1,4,1]
    // Multiplication wraps before the bucket reduction.
    const next=((Math.imul(4,2654435761)+1)>>>0)%3
    const answer=two.slice()
    answer.splice(0,3,0,4,1)
    answer.splice(3+3*(next===2?0:next),3,1,4,1)
    pending(two,1,0,0,1,answer)
    pending([1,1,1,0,0,0,0,0,0,1,1,1,1,4],1,0,0,1,[0,1,4,1,1,4,0,0,0,1,1,1,1,4])
    const stack=Buffer.alloc(4*(3+3*5+2*6))
    function step(op,x,y,expected){
        const result=invoke('pending',[op,5,x,y],stack.length,'words',stack)
        assert.equal(result.n,expected)
        result.data.copy(stack)
        return [stack.readUInt32LE(4),stack.readUInt32LE(8)]
    }
    for(const [x,y] of [[0,0],[0,4],[0,9],[0,14],[0,9],[0,4]]) step(0,x,y,0)
    step(0,123,456,-1)
    for(const y of [4,9,14,0])assert.deepEqual(step(1,0,0,1),[0,y])
    step(1,0,0,0)
}

export function leafGuards(call,assert) {
    // A complete, unscoped template is copied atomically on the fast path.
    const poison=Buffer.alloc(80,0xed)
    const short=call('derive_emit',[0,0],80,'i64',poison)
    assert.equal(short.n,-1)
    assert.deepEqual(short.data,poison)
    const u=(...x)=>Uint32Array.from(x)
    for(const hook of [43,44,0xffffffff])assert.equal(call('derives_hook_error',[hook],256).n,-3)
    for(let hook=0;hook<=42;hook++){
        const r=call('derives_hook_error',[hook],512)
        assert(r.n>0)
        assert.match(r.data.toString('utf8',0,r.n),/^event attachment needs exactly one ".+" hook; restore the DOM attachment seam$/s)
        assert.equal(call('derives_hook_error',[hook],r.n-1).n,-1)
    }
    for(const [mode,flags,src,issue,n] of [
        [5,0,[],[0],-3],[0,64,[],[0],-3],[0,0,[],[],-3],[0,0,[255],[0],-2],[4,63,[],[0],-3],[0,63,[65],[0],1]
    ])assert.equal(call('leaf_updates_emit',[mode,flags,Buffer.from(src),u(),u(...issue)],200).n,n)
    const src=Buffer.from('const bindingCache=new Map(),regionCache=new Map();')
    const near=Buffer.from(src)
    near[0]=88
    const missed=call('leaf_updates_emit',[3,0,near,u(),u(0)],8192)
    assert.equal(missed.n,-3)
    assert.equal(missed.issue,41)
    const partial=Buffer.from('X*turn.validate*/prepared=view();')
    const turn=call('leaf_updates_emit',[1,0,partial,u(),u(99)],128)
    assert.equal(turn.n,-3)
    assert.equal(turn.issue,0)
    for(const [inputs,ids] of [[u(),''],[u(0),'0'],[u(4294967295,10),'4294967295,10']]){
        const r=call('leaf_updates_emit',[3,0,src,inputs,u(0)],8192)
        assert(r.n>0)
        assert(r.data.toString('utf8',0,r.n).startsWith(src.toString()+'const leafInputs=['+ids+'];'))
    }
}
