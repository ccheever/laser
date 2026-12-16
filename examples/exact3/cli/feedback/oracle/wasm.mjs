import fs from 'node:fs'
import assert from 'node:assert/strict'
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
const base=k.memory.grow(2)*65536
const m=Buffer.from(k.memory.buffer)
let calls=0
for(const name of Object.keys(k).filter(s=>s.startsWith('laser_test_xcli_'))){
    assert.equal(k[name](base),0,name)
    assert.equal(m[base],1,name)
    calls++
}
assert.equal(calls,Number(process.argv[2]))
function view(i,n){
    const p=base+32+8*i
    m.writeUInt32LE(start(i),p)
    m.writeUInt32LE(n,p+4)
    return p
}
const start=i=>base+512+8192*i
for(const s of [Buffer.from([0xff]),Buffer.from('https://a.b'),Buffer.from('--token a'),Buffer.from('pwd=abcd'),Buffer.from('')]){
    s.copy(m,start(0))
    for(let room=0;room<=20;room++){
        for(const [tmp,d,stats] of [[room,64,2],[64,room,2],[room,room,1]]){
            for(const [i,n] of [[1,tmp],[2,d],[3,stats*4]])m[start(i)+n]=233
            assert.equal(k.laser_xcli_redact(view(0,s.length),view(1,tmp),view(2,d),view(3,stats),base),0)
            const n=s[0]===45?18:s[0]===112?14:s.length
            assert.equal(Number(m.readBigInt64LE(base)),s[0]===255||stats<2?-2:Math.min(tmp,d)<n?-1:n)
            for(const [i,n] of [[1,tmp],[2,d],[3,stats*4]])assert.equal(m[start(i)+n],233)
            calls++
        }
        assert.equal(k.laser_xcli_repro_url(view(0,s.length),view(2,room),base),0)
        assert.equal(Number(m.readBigInt64LE(base)),s[0]===255?-2:s[0]!==104?0:room<s.length?-1:s.length)
        calls++
    }
}
const names=['android','ios','linux','macos','tvos','watchos','web','windows',
            'exact3-structural-v1','CONTRACT-SYNTAX','no app.contract found for --surface',
            'read app.contract: ','app.contract','app.json']
for(let i=0;i<=names.length;i++){
    const n=names[i]?.length||1
    for(const cap of [n-1,n,n+1]){
        m[start(2)+cap]=244
        assert.equal(k.laser_xcli_surface_text(i,view(2,cap),base),0)
        assert.equal(Number(m.readBigInt64LE(base)),cap<n||i===names.length?-1:n)
        assert.equal(m[start(2)+cap],244)
        if(i<names.length&&cap>=n)assert.equal(m.toString('utf8',start(2),start(2)+n),names[i])
        calls++
    }
}
for(let op=0;op<=6;op++){
    for(let size=0;size<=8;size++){
        for(const [len,shift,ok] of [[5,0,1],[6,1,1],[6,0,0],[6,0,1]]){
            m.fill(0,start(3),start(3)+24)
            m.writeUInt32LE(op+shift,start(3))
            for(let i=0;i<size;i++)m.writeUInt32LE(i+1,start(1)+4*i)
            let expect=op+1
            if(!ok&&op===1) expect=10
            if(!ok&&op===2) expect=11
            if(shift||len<6||op>4||op===3&&ok&&size%4) expect=0
            assert.equal(k.laser_xcli_surface(op,ok,view(1,size),view(0,0),view(3,len),base),0)
            assert.equal(m.readUInt32LE(base),expect)
            if(expect===4&&ok&&size===8)assert.equal(m.readUInt32LE(start(3)+12),30)
            calls++
        }
    }
}
const stale=Buffer.from('{"hosts":["ios"]}')
stale.copy(m,start(0))
m.writeUInt32LE(4,start(3))
assert.equal(k.laser_xcli_surface(4,0,view(1,0),view(0,stale.length),view(3,6),base),0)
assert.equal(m.readUInt32LE(start(3)+16),64)
calls++


function check32(expected,fn,...args){
    assert.equal(fn(...args,base),0)
    assert.equal(m.readUInt32LE(base),expected)
    calls++
}
function put(i,s){
    const b=Buffer.from(s)
    b.copy(m,start(i))
    return view(i,b.length)
}
function state(op,kind,len,shift){
    m.writeUInt32LE(op+shift,start(3))
    m.writeUInt32LE(kind,start(3)+4)
    return view(3,len)
}
for(const ok of [0,1]){
    for(const [len,shift] of [[2,0],[1,0],[2,1],[0,0]]){
        for(let op=0;op<=20;op++){
            for(let kind=0;kind<5;kind++){
                let expect=0
                if(len>=2&&!shift&&kind<4){
                    if(op===0)expect=[1,9,10,10][kind]
                    if(op>=1&&op<=3)expect=ok?(op===3?31:30):op+1
                    if(op===4)expect=32
                    if(op===9||op===19)expect=33+ok
                    if(op>=10&&op<=18)expect=ok?34:op===18&&kind===2?33:op+1
                }
                check32(expect,k.laser_xcli_environment,op,ok,put(0,'never'),state(op,kind,len,shift))
            }
            for(const n of [15,16,17]){
                const replies=[ok?2:1,ok&&n>=16?7:2,ok?3:10,ok?4:11,ok?5:12,9]
                check32(len===2&&!shift?(replies[op]||0):0,k.laser_xcli_salt,op,ok,n,state(op,1,len,shift))
            }
            const paths=[1,ok?2:4,ok?4:3,4,ok?6:5]
            check32(len>0&&!shift?(paths[op]||0):0,k.laser_xcli_project_key,op,ok,state(op,0,len,shift))
        }
    }
}
const labels=['EXACT3_FEEDBACK_CONFIG_DIR','XDG_CONFIG_HOME','HOME','.config','exact3-config',
    'exact3','feedback.json','expo-feedback','salt','EXACT3_FEEDBACK',
    'CI','GITHUB_ACTIONS','KUBERNETES_SERVICE_HOST','BUILDKITE','CIRCLECI','GITLAB_CI','EXACT3_SANDBOX',
    '/.dockerenv','/run/.containerenv','EXACT3_AGENT_SANDBOX','create salt dir: ','getrandom failed: ',
    'write salt: ','git','rev-parse','--git-common-dir','--show-toplevel','create feedback config dir: ',
    'write feedback config: ','*']
for(const [id,value] of labels.entries()){
    for(const cap of [value.length-1,value.length]){
        assert.equal(k.laser_xcli_identity_text(id,view(2,cap),base),0)
        assert.equal(Number(m.readBigInt64LE(base)),cap<value.length?-1:cap)
        if(cap===value.length)assert.equal(m.toString('utf8',start(2),start(2)+cap),value)
        calls++
    }
}
for(const [s,want] of [[' \t\n', ''],[' /abc ','/abc'],['\u2003π/.git\n','π/.git'],[Buffer.from([255]),null]]){
    for(const ok of [0,1]){
        for(const cap of [0,32]){
            const n=want===null?-2:Buffer.byteLength(want)
            assert.equal(k.laser_xcli_git(ok,put(0,s),view(2,cap),base),0)
            assert.equal(Number(m.readBigInt64LE(base)),!ok?0:cap<n?-1:n)
            if(ok&&n>0&&cap>=n)assert.equal(m.toString('utf8',start(2),start(2)+n),want)
            calls++
        }
    }
}
const crypto=await import('node:crypto')
const digest=s=>crypto.createHash('sha256').update(s).digest('hex')
for(let op=0;op<=5;op++){
    for(const n of [0,15,16,17,64]){
        const data=Buffer.alloc(n,255)
        const want=[data.toString('hex'),'ffffffff-ffff-4fff-bfff-ffffffffffff',digest(data),
            digest(Buffer.concat([data,Buffer.from('|project')])).slice(0,12),digest('fallback-salt|project').slice(0,12),''][op]
        const need=op===3?n+8:op===4?21:0
        for(const tmp of new Set([0,Math.max(0,need-1),need,128])){
            for(const cap of new Set([0,Math.max(0,want.length-1),want.length,256])){
                const expected=op===5||op===1&&n!==16?-2:tmp<need||cap<want.length?-1:want.length
                m[start(2)+cap]=251
                assert.equal(k.laser_xcli_identity_bytes(op,put(0,data),put(1,'project'),view(3,tmp),view(2,cap),base),0)
                assert.equal(Number(m.readBigInt64LE(base)),expected,JSON.stringify({n,op,cap,tmp}))
                assert.equal(m[start(2)+cap],251)
                if(expected>=0)assert.equal(m.toString('utf8',start(2),start(2)+want.length),want)
                calls++
            }
        }
    }
}
for(const t of [0n,951782400n,253402300799n]){
    const iso=new Date(Number(t)*1000).toISOString().replace('.000','')
    for(let cap=0;cap<=iso.length;cap++){
        m[start(0)+cap]=174
        assert.equal(k.laser_xcli_utc(t,view(0,cap),base),0)
        assert.equal(Number(m.readBigInt64LE(base)),cap<iso.length?-1:iso.length)
        if(cap===iso.length)assert.equal(m.toString('utf8',start(0),start(0)+cap),iso)
        assert.equal(m[start(0)+cap],174)
        calls++
    }
}
for(const [n,op] of [[1,1],[2,2],[3,3],[4,4],[5,5]]){
    for(const [size,shift] of [[3,0],[2,0],[3,1]]){
        for(const [s,value] of [[' x ',1],['x',1],['..',0],['',0],[Buffer.from([255]),0]]){
            for(const gap of [14399,14400,14401]){
                for(const cap of [0,64]){
                    const accepted=value&&(op===2||s==='x')
                    let expect=op===3?(gap>14400?5:4):op===4?6:accepted?cap?3:0:op===1?2:5
                    if(size<3||shift||op>4)expect=0
                    m[start(4)+cap]=246
                    check32(expect,k.laser_xcli_resume,op,1,0,BigInt(1+gap),1n,put(0,s),state(op,2,size,shift),view(4,cap))
                    assert.equal(m[start(4)+cap],246)
                }
            }
        }
    }
}
for(const note of [0,1]){
    for(const [n,count,room] of [[0,0,1],[1,2,1],[0,2,2],[1,2,2]]){
        for(let cap=0;cap<=6;cap++){
            for(const seq of [0,1,2]){
                m.writeBigUInt64LE(8n,start(0))
                const expect=!note&&(count!==n+1||room<count)?-2:cap<5||(!note&&seq===0)?-1:note?5:261
                assert.equal(k.laser_xcli_ledger(note,0n,view(0,n),view(1,count),view(2,room),view(3,seq),view(4,cap),base),0)
                assert.equal(Number(m.readBigInt64LE(base)),expect)
                calls++
            }
        }
    }
}
for(const [s,mode] of [['n-73',3],['r-2',4],['+',0],['n-+',2],['1x',0],[Buffer.from([255]),0]]){
    assert.equal(k.laser_xcli_seq(put(0,s),mode,base),0)
    assert.equal(m.readBigUInt64LE(base),0n)
    calls++
}
for(const [i,s] of ['unrecovered_failure','retry_streak','diff_check','error_code','exact3','cli','diff-check'].entries()){
    for(const cap of [s.length,s.length-1]){
        assert.equal(k.laser_xcli_audit_word(i,view(2,cap),base),0)
        assert.equal(Number(m.readBigInt64LE(base)),cap===s.length?cap:-1)
        if(cap===s.length)assert.equal(m.toString('utf8',start(2),start(2)+cap),s)
        calls++
    }
}
for(const line of fs.readFileSync(new URL('./audit.jsonl',import.meta.url),'utf8').trim().split('\n')){
    const [hex,[summary,receipts,events,count]]=JSON.parse(line)
    const buf=Buffer.from(hex,'hex')
    const cap=receipts.reduce((a,r)=>a+Buffer.byteLength(r.description),0)
    const slots=23+count*11
    const probe=(g,tmp,room,bytes,expected)=>{
        m.fill(0xac,start(2),start(2)+1024)
        m[start(3)+bytes]=99
        assert.equal(k.laser_xcli_audit(put(0,g),view(1,tmp),view(2,room),view(3,bytes),base),0)
        assert.equal(Number(m.readBigInt64LE(base)),expected)
        assert.equal(m[start(3)+bytes],99)
        assert.equal(m[start(2)+room*4],0xac)
        calls++
    }
    probe(buf,256,slots,cap,cap)
    assert.equal(m.readUInt32LE(start(2)),summary.totalReceipts)
    assert.equal(m.readUInt32LE(start(2)+44),events.length)
    probe(buf,256,slots-1,cap,-1)
    if(cap)probe(buf,256,slots,cap-1,-1)
    if(count)probe(buf,count-1,slots,cap,-1)
    probe(buf.subarray(0,15),256,slots,cap,-2)
    for(const at of [0,4,8]){
        const bad=Buffer.from(buf)
        bad.writeUInt32LE(0xffffffff,at)
        probe(bad,256,slots,cap,-2)
    }
}
for(const [target,expected] of [['a',0],['ALWAYS',0],['status',1],['always',21],['',0]]){
    const n=Buffer.byteLength('unknown feedback action '+String.fromCharCode(96)+target+String.fromCharCode(96)+' (expected: status | begin | note | need | checkpoint | ack | audit | preview | stage | send | delete | ask | local | always | never | cohort | reset-id | clear)')
    for(const cap of [0,n-1,n]){
        assert.equal(k.laser_xcli_feedback(1,put(0,target),1,view(1,cap),base),0)
        assert.equal(Number(m.readBigInt64LE(base)),expected||(cap<n?0:-n))
        calls++
    }
}
for(let op=0;op<=8;op++){
    for(const yes of [0,1]){
        for(const [shift,len] of [[0,1],[0,0],[1,1]]){
            const want=[1,yes?7:2,yes?7:3,yes?5:4,yes?5:7,yes?6:7,7]
            check32(!shift&&len?(want[op]||0):0,k.laser_xcli_record_cli_exit,op,yes,put(0,'check'),state(op,0,len,shift))
        }
    }
}
for(const [data,n] of [[[1],-2],[[1,0,0,0],-2],[[],11],[[0,0,0,0],4],[[1,0,0,0,97],5],[[2,0,0,0,122,46],6]]){
    for(let cap=0;cap<=12;cap++){
        m[start(1)+cap]=239
        assert.equal(k.laser_xcli_exit_codes(1,put(0,data),view(1,cap),base),0)
        assert.equal(Number(m.readBigInt64LE(base)),cap<n?-1:n)
        assert.equal(m[start(1)+cap],239)
        calls++
    }
}
const pair=[1,0,0,0,97,1,0,0,0,98]
assert.equal(k.laser_xcli_exit_codes(0,put(0,pair),view(1,10),base),0)
assert.equal(Number(m.readBigInt64LE(base)),10)
assert.equal(m[start(1)+9],66)
calls++
for(const action of [2,3,4,5,6,7]){
    const g=Buffer.alloc(56)
    for(const size of [55,56]){
        for(const disabled of [0,1]){
            assert.equal(k.laser_xcli_note_plan(action,disabled,put(0,g.subarray(0,size)),view(1,128),base),0)
            const n=Number(m.readBigInt64LE(base))
            if(disabled)assert.equal(n,-1)
            else if(size!==56||action<3||action>6)assert.equal(n,0)
            else{
                assert.ok(n< -2)
                for(const cap of [0,-n-3,-n-2]){
                    assert.equal(k.laser_xcli_note_plan(action,0,put(0,g),view(1,cap),base),0)
                    assert.equal(Number(m.readBigInt64LE(base)),cap===-n-2?n:0)
                    calls++
                }
            }
            calls++
        }
        for(const [room,d,tmp] of [[15,32,32],[16,3,32],[16,32,3],[16,32,32]]){
            const rc=k.laser_xcli_note(action,put(0,g.subarray(0,size)),put(1,'test'),0n,
                view(2,tmp),view(3,d),view(4,room),base)
            assert.equal(rc,0)
            const invalid=room<16||size<56||action<3||action>6
            assert.equal(Number(m.readBigInt64LE(base)),invalid?-2:Math.min(d,tmp)<4?-1:4)
            calls++
        }
    }
}
for(const [s,expected] of [[Buffer.from('abcdefgh'),-1],[Buffer.from([255]),-2]]){
    const g=Buffer.alloc(60+s.length)
    g.writeUInt32LE(56,28)
    g.writeUInt32LE(s.length,56)
    s.copy(g,60)
    const rc=k.laser_xcli_note(3,put(0,g),put(1,'a'),0n,view(2,32),view(3,2),view(4,16),base)
    assert.equal(rc,0)
    assert.equal(Number(m.readBigInt64LE(base)),expected)
    calls++
}
for(const mode of [4,255,0xffffffff]){
    assert.equal(k.laser_xcli_feedback_gate(mode,base),0)
    assert.equal(m.readUInt32LE(base),0)
    calls++
}
assert.equal(k.laser_xcli_feedback_policy(2,put(0,Buffer.from([255])),1,1,1,1,1n,0n,0n,base),0)
assert.equal(m.readUInt32LE(base),0)
calls++
for(const id of [0,1,2,3,4,5,6,7,8,9]){
    assert.equal(k.laser_xcli_policy_message(id,view(0,3),base),0)
    assert.equal(m.readBigInt64LE(base),-1n)
    calls++
}
for(const [op,input,key,label,tmp,rows,room,info,want] of [
    [0,'{}','','',2,7,1,2,-1],[0,'{}','','',1,7,100,2,-2],
    [0,'{}','','',2,6,100,2,-2],[0,'{}','','',2,7,100,1,-2],
    [8,'{}','','',2,7,100,2,-2],[4,'{}',Buffer.from([255]),'',4,7,100,2,-2],
    [3,'{}','a',Buffer.from([255]),4,7,200,2,-2],
    [1,'{"projects":{"a":["local",true,"x"]}}','a','',60,64,0,2,-1]
]){
    assert.equal(k.laser_xcli_config(op,put(0,input),put(1,key),put(2,label),0,
        view(3,tmp),view(4,rows),view(5,room),view(6,info),base),0)
    assert.equal(Number(m.readBigInt64LE(base)),want)
    calls++
}
for(const [op,success,pending,room,want] of [
    [0,0,0,32,1],[1,1,1,32,2],[2,1,2,32,3],[3,0,3,32,4],
    [1,0,1,32,-28],[2,0,2,32,-23],[2,0,2,1,0],[1,1,0,32,0]
]){
    m.writeUInt32LE(pending,start(0))
    assert.equal(k.laser_xcli_cfg_write(op,success,view(0,1),view(1,room),base),0)
    assert.equal(Number(m.readBigInt64LE(base)),want)
    if(want<0)assert.equal(m.subarray(start(1),start(1)-want).toString(),
        op===1?'create feedback config dir: ':'write feedback config: ')
    calls++
}
for(const [status,diff,slots,room,want] of [
    ['','',0,0,0],[' M a','',1,5,-1],[' M a','b',2,5,-1],
    [' M b','d',4,2,2],[' M b\0 M d','',2,4,-1],[' M abc','b',4,1,-1],
    [' M a','a',2,2,1],[' M a','',2,0,-1],['',Buffer.from([255]),2,2,-1]
]){
    assert.equal(k.laser_xcli_changed(put(0,status),put(1,diff),view(2,slots),view(3,room),base),0)
    assert.equal(Number(m.readBigInt64LE(base)),want)
    calls++
}
for(const [op,root,head,want] of [[0,0,0,1],[1,0,0,5],[1,1,0,2],[2,1,0,4],[2,1,1,3],[3,1,1,4],[4,0,1,0]]){
    assert.equal(k.laser_xcli_git_query(op,root,head,base),0)
    assert.equal(m.readUInt32LE(base),want)
    calls++
}
for(const [has,name,expected] of [[1,'x','.x.tmp.1234'],[0,'','.file.tmp.1234'],[1,'β','.β.tmp.1234']]){
    const size=Buffer.byteLength(expected)
    for(let cap=0;cap<=size;cap++){
        assert.equal(k.laser_xcli_temp_name(has,put(0,name),put(1,'1234'),view(2,cap),base),0)
        assert.equal(Number(m.readBigInt64LE(base)),cap===size?size:-1)
        if(cap===size)assert.equal(m.subarray(start(2),start(2)+size).toString(),expected)
        calls++
    }
}
const small=Buffer.from('{"ts":"t","receiptId":"r","reason":""}')
for(const [kind,s,room,n,want] of [
    [3,small,2*small.length,20,2],[4,small,128,20,-2],
    [3,small,2*small.length-1,20,-2],[3,small,128,19,-2],
    [3,Buffer.from([255]),2,20,-1],[3,'null',8,20,-1]
]){
    assert.equal(k.laser_xcli_read_record(kind,put(0,s),view(1,room),view(2,n),base),0)
    assert.equal(Number(m.readBigInt64LE(base)),want)
    calls++
}
assert.equal(k.laser_xcli_read_record(3,put(0,small),view(1,128),view(2,20),base),0)
assert.equal(m.readBigInt64LE(base),2n)
calls++
const receipt='{"ts":"t","receiptId":"r","reason":"","secretMatches":0,"highEntropyHits":0}\n'
for(let cap=0;cap<=receipt.length;cap++){
    m[start(3)+cap]=67
    assert.equal(k.laser_xcli_write_record(3,view(1,2),view(2,20),view(3,cap),base),0)
    assert.equal(Number(m.readBigInt64LE(base)),cap===receipt.length?cap:-1)
    assert.equal(m[start(3)+cap],67)
    if(cap===receipt.length)assert.equal(m.subarray(start(3),start(3)+cap).toString(),receipt)
    calls++
}
for(const [kind,text,cells] of [[4,2,20],[3,2,19],[3,1,20]]){
    assert.equal(k.laser_xcli_write_record(kind,view(1,text),view(2,cells),view(3,128),base),0)
    assert.equal(m.readBigInt64LE(base),-2n)
    calls++
}
for(const [s,want] of [['a\r\n   \nβ\n',['a','β']],['',[]],['\n\u3000\nx\r',['x\r']],
                         [Buffer.from([97,10,255]),[]]]){
    m.fill(0,start(1),start(1)+12)
    const bytes=Buffer.from(s)
    for(const expected of [...want,null]){
        assert.equal(k.laser_xcli_record_line(put(0,bytes),view(1,3),base),0)
        assert.equal(m.readUInt32LE(base),expected===null?0:1)
        if(expected!==null){
            const a=m.readUInt32LE(start(1)+4),b=m.readUInt32LE(start(1)+8)
            assert.equal(bytes.subarray(a,b).toString(),expected)
        }
        calls++
    }
}
for(const [kind,op,prev,k0,n] of [[0,0,0,0,4],[4,0,0,0,4],[1,0,0,0,3],[1,2,3,1,4],[2,6,6,1,4],[1,10,10,1,4]]){
    m.writeUInt32LE(prev,start(1))
    m.writeUInt32LE(k0,start(1)+4)
    assert.equal(k.laser_xcli_store(kind,op,1,view(1,n),base),0)
    assert.equal(m.readUInt32LE(base),0)
    calls++
}
for(let i=0;i<=12;i++){
    assert.equal(k.laser_xcli_store_name(i,view(0,i===12?16:1),base),0)
    assert.equal(m.readBigInt64LE(base),-1n)
    calls++
}
for(const [op,seal,opened,input,n] of [
    [1,1,0,'abc',4],[8,1,1,Buffer.from([255]),4],[3,0,0,Buffer.from([255]),4],
    [8,0,1,'x',4],[0,0,0,'',3],[10,1,1,'',4]
]){
    m.writeUInt32LE(op,start(2))
    m.writeUInt32LE(opened,start(2)+4)
    assert.equal(k.laser_xcli_lifecycle(op,seal,1,0n,put(0,input),put(1,'x'),view(2,n),view(3,40),base),0)
    assert.equal(m.readUInt32LE(base),0)
    calls++
}
for(const [op,pending,mode,atomic,n] of [[2,1,0,0,3],[12,12,1,1,3],[0,0,0,1,2],[7,7,1,0,3]]){
    m.writeUInt32LE(pending,start(2))
    m.writeUInt32LE(mode,start(2)+4)
    assert.equal(k.laser_xcli_file_step(op,atomic,1,view(2,n),base),0)
    assert.equal(m.readUInt32LE(base),0)
    calls++
}
const markers=new Map([[5,'EXACT3_FEEDBACK_AGENT'],[10,'schema.ts'],[11,'manifest.json'],[12,'.ibex'],[13,'.ibex3'],[15,'invalid --repro-url (must be https://)']])
for(const id of [0,5,10,11,12,13,15]){
    const want=markers.get(id)
    for(const cap of [1,80]){
        assert.equal(k.laser_xcli_stage_word(id,view(0,cap),base),0)
        const n=Number(m.readBigInt64LE(base))
        assert.equal(n,cap===1||!want?-1:want.length)
        if(n>0)assert.equal(m.subarray(start(0),start(0)+n).toString(),want)
        calls++
    }
}
for(const [op,s,cap,want] of [[3,'',2,-2],[4,'X',0,-1],[5,Buffer.from([255]),8,-2],[6,'',4,-1]]){
    assert.equal(k.laser_xcli_stage_agent(op,1,put(0,s),view(1,cap),base),0)
    assert.equal(Number(m.readBigInt64LE(base)),want)
    calls++
}
for(const [input,cap,n,want] of [['text',1,2,-1],['',16,1,-2],[Buffer.from([255]),20,2,-2],['ok',32,2,0]]){
    m.writeBigUInt64LE(2n,start(3))
    m.writeBigUInt64LE(9n,start(3)+8)
    assert.equal(k.laser_xcli_stage_scan(1,put(0,input),7n,3n,view(1,cap),view(2,cap),view(3,n),base),0)
    assert.equal(Number(m.readBigInt64LE(base)),want)
    assert.equal(m.readBigUInt64LE(start(3)),want===0?9n:2n)
    assert.equal(m.readBigUInt64LE(start(3)+8),want===0?12n:9n)
    calls++
}
const [stageIndex,packetHex,payloadDigest]=JSON.parse(fs.readFileSync(new URL('./staging.jsonl',import.meta.url),'utf8').split('\n')[0])
assert.equal(stageIndex,0)
const packet=Buffer.from(packetHex,'hex')
for(const [i,v] of [9,7,2].entries())m.writeBigUInt64LE(BigInt(v),start(1)+8*i)
for(const [mode,want] of [['short',-2],['offset',-2],['length',-2],['missing',-2],['utf8',-2],['slots',-2],['products',-2],['hash',-2],['tmp',-1],['tape',-1],['dst',-1],['ok',1]]){
    const g=Buffer.from(packet)
    if(mode==='offset')g.writeUInt32LE(g.length,0)
    if(mode==='length')g.writeUInt32LE(0xffffffff,64)
    if(mode==='missing')g.writeUInt32LE(0,0)
    if(mode==='utf8')g[68]=255
    const rc=k.laser_xcli_stage_payload(put(0,mode==='short'?g.subarray(0,63):g),view(1,mode==='slots'?2:3),mode==='products'?4:0,1,
        view(2,mode==='tmp'?4:2048),view(3,mode==='tape'?4:2048),view(4,mode==='dst'?4:2048),view(5,mode==='hash'?63:64),base)
    assert.equal(rc,0,mode)
    const n=Number(m.readBigInt64LE(base))
    assert.equal(n>0?1:n,want,mode)
    if(n>0)assert.equal(m.subarray(start(5),start(5)+64).toString(),payloadDigest)
    calls++
}
for(const [act,op,pending,owner,words] of [[9,3,4,9,2],[8,4,4,7,2],[20,8,8,20,1],[6,0,0,0,2],[9,10,10,9,2]]){
    m.writeUInt32LE(pending,start(0))
    m.writeUInt32LE(owner,start(0)+4)
    assert.equal(k.laser_xcli_feedback_step(act,op,1,0,view(0,words),base),0)
    assert.equal(m.readUInt32LE(base),0)
    assert.equal(m.readUInt32LE(start(0)),pending)
    assert.equal(m.readUInt32LE(start(0)+4),owner)
    calls++
}
for(const [s,n,expected] of [[Buffer.from([255]),5,-3],['hello',4,-1],['hello',5,5]]){
    assert.equal(k.laser_xcli_local_label(0,1,put(0,s),view(1,n),base),0)
    assert.equal(Number(m.readBigInt64LE(base)),expected)
    calls++
}
for(const [s,tmp,tape,dst,expected] of [['abc',64,64,192,-2],['[]',1,64,192,-1],['{}',64,64,6,-1],['{}',64,64,192,1]]){
    assert.equal(k.laser_xcli_stage_file(put(0,s),put(1,'α'),1n,2n,view(2,tmp),view(3,tape),view(4,dst),base),0)
    const n=Number(m.readBigInt64LE(base))
    assert.equal(n>0?1:n,expected)
    calls++
}
for(const [n,want] of [[0,1],[1,-1],[4,-1],[5,-1],[8,-1],[9,1]]){
    m.fill(0,start(3),start(3)+48)
    const g=Buffer.alloc(n,0)
    assert.equal(k.laser_xcli_audit_display(put(0,'s'),put(1,'v'),put(2,g),view(3,6),view(4,512),view(5,160),view(6,2),base),0)
    const length=Number(m.readBigInt64LE(base))
    assert.equal(length>0?1:length,want)
    if(n===9)assert.match(m.subarray(start(4),start(4)+length).toString(),/1\. \[\] \nNotes/)
    calls++
}
for(const [s,code] of [[Buffer.from([0xff]),1],['http://[0:0:0:0:0:0:0.0.0.1]',0],['http://[0:0:0:0:0:0.0.0.1]',4]]){
    assert.equal(k.laser_xcli_endpoint(put(0,s),base),0)
    assert.equal(m.readUInt32LE(base),code)
    calls++
}
assert.equal(k.laser_xcli_confirm(put(0,[255]),base),0)
assert.equal(m[base],0)
assert.equal(k.laser_xcli_http_result(1,put(0,'ok\n200'),view(1,64),view(2,1),base),0)
assert.equal(m.readBigInt64LE(base),-2n)
calls+=2
for(const [i,word] of [[7,'Send this exact3 feedback payload to collector? [y/N] '],[8,'EXACT3_FEEDBACK_ENDPOINT'],[9,'EXACT3_FEEDBACK_TOKEN']]){
    assert.equal(k.laser_xcli_collector_word(i,view(0,128),base),0)
    assert.equal(m.readBigInt64LE(base),BigInt(word.length))
    assert.equal(m.subarray(start(0),start(0)+word.length).toString(),word)
    calls++
}
for(const [remove,op,owner,code,want] of [[1,7,0,1,0],[0,7,0,3,25],[0,7,0,10,25],[0,17,1,0,0]]){
    m.writeUInt32LE(op,start(0))
    m.writeUInt32LE(owner,start(0)+4)
    m.writeUInt32LE(0,start(0)+8)
    assert.equal(k.laser_xcli_submit(remove,op,1,code,view(0,3),base),0)
    assert.equal(m.readUInt32LE(base),want)
    calls++
}
for(const [op,pending,body,want] of [[0,0,0,1],[1,4,0,0],[2,2,1,0]]){
    m.writeUInt32LE(pending,start(0))
    m.writeUInt32LE(0,start(0)+8)
    assert.equal(k.laser_xcli_transport(op,body,0,view(0,3),base),0)
    assert.equal(m.readUInt32LE(base),want)
    calls++
}
{
    const g=Buffer.from('[{"extra":"x","id":"a","deleteToken":"","sessionId":"","sentAt":"","endpoint":""}]')
    g[g.indexOf('"x"')+1]=255
    m.fill(0,start(1),start(1)+540)
    assert.equal(k.laser_xcli_sent_read(put(0,g),view(1,135),view(2,g.length),view(3,5),base),0)
    assert.equal(m.readBigInt64LE(base),-1n)
    calls++
}
for(const g of [Buffer.alloc(3),Buffer.alloc(4,255),Buffer.alloc(19)]){
    assert.equal(k.laser_xcli_sent_write(put(0,g),view(1,512),base),0)
    assert.equal(m.readBigInt64LE(base),-2n)
    calls++
}
m.writeUInt32LE(2,start(0))
m.writeUInt32LE(1,start(0)+4)
assert.equal(k.laser_xcli_sent_step(2,0,1,0,view(0,2),base),0)
assert.equal(m.readUInt32LE(base),0)
calls++
{
    const g=Buffer.from('{"extra":"x","payload":null,"payloadSha256":"","secretMatches":0,"highEntropyHits":0}')
    g[g.indexOf('"x"')+1]=255
    for(const s of [g,'x','true','null','0','"x"','true{}','null[0,1,2,""]','1[0,1,2,""]']){
        assert.equal(k.laser_xcli_incoming(0,put(0,s),view(1,256),view(2,4),base),0)
        assert.equal(m.readBigInt64LE(base),-1n)
        calls++
    }
}
for(let i=0;i<4;i++){
    const fields=[0,1,2,3].map(j=>put(j,i===j?[255]:'valid'))
    assert.equal(k.laser_xcli_settings_result(5,0,0,...fields,view(4,512),view(5,512),view(6,1),base),0)
    assert.equal(m.readBigInt64LE(base),-2n)
    calls++
    if(i<3){
        assert.equal(k.laser_xcli_feedback_result(3,...fields.slice(0,3),view(4,512),view(5,512),view(6,1),base),0)
        assert.equal(m.readBigInt64LE(base),-2n)
        calls++
    }
}
for(const op of [3,4,5,6,41,42]){
    const args=[put(0,'ab"\x01'),put(1,'\n'),put(2,'zz')]
    assert.equal(k.laser_xcli_feedback_result(op,...args,view(3,512),view(4,512),view(5,1),base),0)
    const n=Number(m.readBigInt64LE(base)),t=m.readUInt32LE(start(5))
    assert(n>0 && t>0)
    for(const [a,b,c] of [[0,t,1],[n-1,t,1],[n,t-1,1],[n,0,1],[n,t,0]]){
        m[start(3)+a]=m[start(4)+b]=233
        assert.equal(k.laser_xcli_feedback_result(op,...args,view(3,a),view(4,b),view(5,c),base),0)
        assert.equal(m.readBigInt64LE(base),c===0?-2n:-1n)
        assert.equal(m[start(3)+a],233)
        assert.equal(m[start(4)+b],233)
        calls++
    }
    calls++
}
console.log(calls)
