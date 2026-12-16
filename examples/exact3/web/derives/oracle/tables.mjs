// Independent predicates for slot selection and private event tables.
export function tables(call,assert){
    const b=(...a)=>Buffer.from(a)
    const u=(...a)=>Uint32Array.from(a)
    const go=(name,...rest)=>call('derives_'+name,...rest)
    const scalar=(name,args,n)=>assert.equal(go(name,args,0,'i32').n,+n,name)
    function result(name,args,n,out,kind='i64'){
        const size=typeof out==='number'?out:out.byteLength
        const got=go(name,args,size,kind,Buffer.alloc(size,0xed))
        assert.equal(got.n,n,name)
        if(typeof out!=='number')assert.deepEqual(got.data,Buffer.from(out.buffer,out.byteOffset,size),name)
    }
    const words=(name,args,n,out)=>result(name,args,n,out,'words')
    const field=(s,a,m,want)=>scalar('field',[Buffer.from(s),a,m],want)
    for(const m of [0,1]){
        for(const word of ['CC-','Cc-NuMber','ONE-TIME-CODE','CURRENT-PASSWORD','NEW-PASSWORD','OFF','TRANSACTION-AMOUNT','TRANSACTION-CURRENCY']){
            const privateWord=!word.startsWith('TRANSACTION')&&word!=='OFF'
            for(const ws of [' ','\t','\n','\r','\f','\v','\u00a0','\0','!']){
                field('a'+ws+word+ws+'b',1,m,(m||privateWord)&&' \t\r\n\f'.includes(ws))
            }
            field(word.slice(0,-1),1,m,word.startsWith('Cc-'))
        }
        for(const word of ['PAssWORD','PASSWORD','password ','p@ssword','ZASSWORD','pass','passwords',''])field(word,0,m,word.toLowerCase()==='password')
        for(const invalid of [[0x80],[0xed,0xa0,0x80],[0xf4,0x90,0x80,0x80],[0xc0,0x80]])field(invalid,1,m,-2)
    }
    for(const [ks,rows,text,mode,n] of [
        [[1],[0,0],[],0,-3],[[1],[0],[],0,-3],[[1],[0,1,0],[],0,-3],
        [[],[],[],2,-3],[[1],[1,0,0,0],[],0,-3],[[1],[0,4,0,0],[],0,-3],
        [[1],[0,2,1,0],[],0,-3],[[1],[0,1,1,1],[1],0,-3],[[1],[0,1,0,1],[255],0,-2],
        [[1],[0,1,1,0],[255],0,1],[[1],[],[],0,1]
    ])result('first_sensitive',[b(...ks),u(...rows),b(...text),mode],n,ks.length)
    for(let kind=0;kind<8;kind++)for(let prop=0;prop<4;prop++)for(const credential of [0,1]){
        const typed=prop%2===0
        const value=Buffer.from(typed?'password':'OFF')
        const eligible=credential?kind>=4&&prop===0:kind%4!==0&&!(kind%4===2&&typed)
        result('first_sensitive',[b(kind),u(0,prop,0,value.length),value,credential],+!eligible,b(+eligible))
    }
    result('first_sensitive',[b(5),u(0,1,0,7),Buffer.from('cc-name'),1],0,b(1))
    result('seeds',[u(3),new Uint32Array(12),u()],-3,0)
    // The heap prefers the left child on a tie and leaves an equal
    // parent in place. Pin the row index in addition to the key.
    for(const [keys,order] of [
        [[0,0],[1]],[[0,1,1],[0,2]],[[0,1,2],[0,1,2]],[[0,1],[0,1]],
        [[1,3,2,0],[3,0,2,1]]
    ])words('sinks',[u(...keys.flatMap(k=>[k,0,0,0,0])),b(1)],order.length,u(...order))
    for(const [handlers,actions,writes,len,n] of [
        [[],[0],[],0,-3],[[0],[],[],0,-3],[[0],[1,0,0,0],[],1,-3],
        [[0],[0,0,1,0],[],1,-3],[[0],[0,0,1,1],[0],1,-3],[[0],[0,2,0,0],[],1,-1],
        [[0],[0,0,0,1],[1],1,-1],[[0],[0,0,1,0],[1],0,0],[[0],[1,1,0,0],[],1,0]
    ])result('seeds',[u(...handlers),u(...actions),u(...writes)],n,len)
    result('seeds',[u(1,1,0),u(1,4,1,2,2,5,0,2),u(5,3,3)],5,b(0,1,1,1,1,1))
    words('excluded_indices',[u(4,1,3,0,2,1),b(0,2,0,1)],3,u(1,2,5))
    words('excluded_indices',[u(0),b(1)],-1,0)
    for(const [row,mask,n,size] of [[[0],[0],-3,4],[[4,0,0,0,0],[1],-3,4],[[0,0,0,0,1],[1],-3,4],[[3,0,0,0,0],[1],-1,0]])words('sinks',[u(...row),b(...mask)],n,size)
    for(let length=0;length<16;length++){
        const rows=Array.from({length},(_,i)=>[(i+3)%4,2,3,16-i,i])
        const mask=rows.map((_,i)=>i%3===1?0:1)
        const ids=rows.flatMap((r,i)=>mask[i]?[i]:[]).sort((a,b)=>rows[a][0]-rows[b][0]||b-a)
        words('sinks',[u(...rows.flat()),b(...mask)],ids.length,u(...ids))
    }
    for(let flags=0;flags<1024;flags++){
        scalar('flat',[flags,b(9),u(0,0,8),u()],(flags&127)===64&&flags<512)
        scalar('enabled',[flags,2],!!(flags&256)&&!(flags&128))
    }
    for(const [slots,nodes,arms,ok] of [
        [[4],[0,0,8],[],0],[[],[0,0,8,0],[],0],[[],[0,0,8],[0],0],
        [[],[0,0,24],[],0],[[],[0,0,8],[0,0,1],0],[[],[0,0,8],[0,0,0],1]
    ])scalar('flat',[64,b(...slots),u(...nodes),u(...arms)],ok)
    scalar('flat',[64,b(),u(0,0,8),u(0,0,0,0,0,1)],0)
    scalar('flat',[64,b(),u(0,0,9),u()],1)
    scalar('flat',[64,b(),u(0,0,0,0,0,8),u()],1)
    scalar('flat',[64,b(),u(0,0,0,0,0,0),u(0,0,0,0,0,0)],0)
    const okread=u(1,0,1,5)
    result('leaves',[0,b(9),u(0,1,0),u(0,0,1),u(1,0,1,5,0,0,0,0)],0,b(0))
    result('leaves',[0,b(9),u(0,1,0),u(0,0,1),u(0,0,0,0,1,0,1,5)],0,b(0))
    result('leaves',[0,b(9),u(2,1,0,0,0,0),u(0,0,1),okread],1,b(1))
    result('leaves',[0,b(9),u(3,1,0,0,0,0),u(0,0,1),okread],-3,1)
    result('leaves',[0,b(9),u(0,1,0,0,0,0),u(0,0,1),u(3,0,1,5)],-3,1)
    result('leaves',[0,b(9),u(0,3,0),u(0,0,0,0,0,1),okread],-3,1)
    result('leaves',[0,b(9),u(0,1,0,0,0,0),u(3,0,1),okread],-3,1)
    result('leaves',[0,b(9),u(0,1,0,0,2,0),u(2,0,0,0,0,1),okread],1,b(1))
    result('leaves',[0,b(9),u(0,1,0),u(0,2,0,0,3,0,0,4,0,0,5,0,0,6,0,0,0,1),okread],1,b(1))
    result('leaves',[0,b(9),u(0,1,0,3,0,0,4,0,0,5,0,0,6,0,0,7,0,0,0,0,0),u(2,0,1),okread],1,b(1))
    result('leaves',[64,b(10),u(2,0,0,0,0,9),u(),okread],0,b(0))
    result('leaves',[64,b(10),u(2,0,0,0,0,8),u(),okread],1,b(1))
    result('leaves',[0,b(9),u(0,1,0),u(0,0,1),u(1,0,0,5,1,0,1,5)],0,b(0))
    scalar('shape_code',[u(6,0,40)],0)
    for(const [nodes,arms,rows] of [
        [[0],[],[]],[[],[0],[]],[[],[],[0]],[[],[],[0,1,0,0]],[[],[],[1,0,1,5]],
        [[2,0,0],[],[1,0,1,5]],[[0,1,0],[],[1,0,1,5]],[[0,1,0],[2,0,1],[1,0,1,5]],
        [[0,1,0],[0,1,1],[1,0,1,5]],[[1,1,0],[1,0,0],[1,0,1,5]]
    ])result('leaves',[0,b(9),u(...nodes),u(...arms),u(...rows)],-3,1)
    result('leaves',[0,b(9),u(),u(),u()],-1,0)
    result('leaves',[0,b(9),u(0,1,0,0,0,0),u(2,0,1),u(1,0,1,5)],1,b(1))
    result('leaves',[0,b(9),u(0,1,0),u(0,2,0,0,0,1),u(1,0,1,5)],1,b(1))
    for(const flat of [0,1])for(const parent of [0,1])for(const kind of [0,1,2,3,4,5,6])for(let prop=0;prop<=5;prop++)for(const shape of [0,4,5,7,9,11,15]){
        const slots=b(...Array.from({length:16},(_,i)=>i).filter(i=>!flat||!(i&4)))
        const rows=u(...Array.from(slots.keys()).flatMap(i=>[2,i,prop,shape]))
        const ok=!(flat&&parent)&&!(kind&6)&&prop>0&&prop<=(flat?4:2)&&([5,7].includes(shape)||flat&&shape===11)
        const answer=slots.map(i=>+(ok&&(flat?[10,11]:[9]).includes(i)))
        result('leaves',[flat*64,slots,u(0,0,8+parent,1,1,kind),u(0,0,1-flat),rows],answer.reduce((x,y)=>x+y),answer)
    }
    for(const name of ['indices','leaf_reads']){
        for(const [reads,reached,n,out] of [
            [[0,1,3,4],[0,2,3],2,u(0,2)],[[3],[0,2],-3,4],[[0],[1],-3,4],[[0],[0],-1,0],
            [[0,3],[0,3],-1,4],[[1,2],[],0,u()]
        ])words(name,[b(1,0,0,2),u(...reads),u(...reached)],n,out)
    }
    for(const reads of [[0,0],[1,0]])words('indices',[b(1,1),u(...reads),u(0,1)],-3,8)
    words('leaf_reads',[b(1,1),u(1,0,1,0),u(0,1)],2,u(0,1))
    for(const ops of [[],[6],[6,0],[40,0],[40,0,6,1,33,4],[6,0,33,3],[7,0,33,4],[6,0,33,4,6,0],[5,1,32,4],[6,0,34,4],[6,0,33,5]]){
        const pairs=ops.filter((v,i)=>i%2===0&&v!==40)
        scalar('shape_code',[u(...ops)],ops.length%2||pairs.length>2?0:pairs.length*4+Number(pairs[0]===6)+2*Number(pairs[1]===33&&ops.at(-1)===4))
    }
}
