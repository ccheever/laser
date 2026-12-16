import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const binary = readFileSync(process.argv[2])
const {instance: {exports: k}} = await WebAssembly.instantiate(binary)
const counts = {}
for (const row of readFileSync(process.argv[3] || "oracle/vectors.tsv","utf8").replace(/\n+$/,"").split("\n")) {
    const [op, m, a, b, status, answer, ...extra] = row.split("\t")
    const expected = Buffer.from(answer,"hex")
    for (const short of expected.length ? [0,1] : [0]) {
        // Reserve host pages beyond the current K heap before each call.
        const pages = Math.ceil((80+(a.length+b.length+answer.length+extra.join("").length)/2)/65536)
        const h = k.memory.grow(pages)*65536
        let ram = Buffer.from(k.memory.buffer)
        let at = h+64
        function slice(offset, bytes, size=1) {
            ram.writeUInt32LE(at,h+offset)
            ram.writeUInt32LE(bytes.length/size,h+offset+4)
            bytes.copy(ram,at)
            at += bytes.length
            return h+offset
        }
        const code = slice(16,Buffer.alloc(12,255),4)
        const left = slice(0,Buffer.from(a,"hex"))
        const right = slice(8,Buffer.from(b,"hex"))
        const third = op==="input" ? slice(40,Buffer.from(extra[0],"hex")) : 0
        const start = at
        const dst = slice(24,Buffer.alloc(expected.length-short))
        assert(at<h+pages*65536)
        if (op==="path") {
            assert.equal(k.laser_web_draw_path(left,right,h+32),0,op)
            assert.equal(Buffer.from(k.memory.buffer).readUInt32LE(h+32),+status,op)
            counts.path=(counts.path??0)+1
            continue
        }
        const [fn,...args] = {
            turn:["draw_turn",left,right,+m,code],
            module:["draw_module",left,right,+m,code],
            layout:["layout_from_contract",left,+m,+b,code],
            emit:["drawing_emit",left,+m],
            pack:["draw_pack",+m],
            runtime:["draw_runtime",left],
            children:["draw_children",BigInt(m),+status,left,right],
            request:["draw_request",left,right,+m,+status,op==="request" ? BigInt(extra[0]??1) : 0n],
            diff:["draw_selected",left,right,+m,+status],
            manifest:+m ? ["draw_manifest_row",left,right,code] : ["draw_manifest_names",left,code],
            input:["draw_publish_input",left,right,third],
            assets:["drawing_publish",left,+m,right]
        }[op]
        assert.equal(k["laser_web_"+fn](...args,dst,h+32),0,op)
        ram=Buffer.from(k.memory.buffer)
        assert.equal(Number(ram.readBigInt64LE(h+32)),short ? -1 : expected.length,op)
        if (!short) {
            if (["turn","module","layout"].includes(op)){
                assert.equal(ram.readUInt32LE(h+64),+status,op)
                if (+status===0) extra.forEach((v,i)=>assert.equal(ram.readUInt32LE(h+68+4*i),+v,op))
            }
            if (op==="manifest")
                status.split(",").forEach((v,i)=>assert.equal(ram.readUInt32LE(h+64+4*i),+v,op))
            assert.deepEqual(ram.subarray(start,at),expected)
        }
        counts[op]=(counts[op]??0)+1
    }
}
assert(counts.turn && counts.module && counts.layout)
if (!process.argv[3]) assert(counts.manifest && counts.input && counts.assets)
if (!process.argv[3]) assert(counts.emit)
console.log(JSON.stringify({counts,calls:Object.values(counts).reduce((a,b)=>a+b),bytes:binary.length}))
