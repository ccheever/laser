"""Each directed edit must change an observable answer in the designated suite."""
import json

SEEDS=[
    ('M7 non-array record','if items==doc.len or doc[items]!=91:', 'if items==doc.len:', 'send'),
    ('M8 JSON whitespace','while start<s.len and s[start]<=32:', 'while start<s.len and s[start]==32:', 'send'),
    ('M9 error order','if not web_modules_uint(s: id, plus: true,',
        'if argc>5: return web_modules_reason(edit why:, at: 0, s: b"sendGameMessage accepts at most one request ID")\n\tif not web_modules_uint(s: id, plus: true,', 'send'),
    ('preview credentials','return info==0 or (info==1 and url[start]==58)', 'return true', 'origin'),
    ('preview loopback','if not secure and not loopback:', 'if not secure and loopback:', 'origin'),
    ('preview address','loopback=name.len>=4 and name.eq_at(0,b"127.")', 'loopback=name.len>=4', 'origin'),
    ('inactive preview', 'if head_size==0 or live==0:', 'if head_size==0 and live==0:', 'preview_files'),
    ('bundle input prefix', 'if status.len==ends.len:', 'if status.len!=ends.len:', 'bundle_files'),
    ('local asset length', 'content: asset.take(size)', 'content: asset.take(0)', 'local_files'),
    ('world delivery precedence', 'flat: delivery): return -3', 'flat: prior): return -3', 'world_files'),
    ('module runtime path', 'path: b"exact-modules.mjs", content:', 'path: b"exact-module.mjs", content:', 'file_keys'),
    ('canonical policy', 'form==1 and ends.len!=1','form==1 and ends.len==1','policy'),
    ('bound origins', 'if bound!=0: limit=ends.len','if bound==0: limit=ends.len','head'),
    ('merge duplicate world','if relation<=0:', 'if relation!=0:', 'world_transfer'),
    ('dynamic scale','selected=i+1','selected=i','option_commit'),
    ('payload depth', 'if depth>64:', 'if depth>65:', 'send'),
    ('message number conversion','Number.isSafeInteger(', 'Number.isInteger(', 'send'),
    ('message field diagnostics','game payload has no field ', 'missing field ', 'send'),
    ('message list projection','b".map(item=>"', 'b".map(v=>"', 'send'),
    ('message optional request','if argc==5:', 'if argc==6:', 'send'),
    ('preview default port','secure and port!=443','secure and port!=444','origin'),
    ('bridge files','length==5 and key.as_slice()', 'length==6 and key.as_slice()', 'bridge'),
    ('typed bridge diagnostic', 'expected a sequence', 'expected an array', 'bridge_diagnostic'),
    ('grants','if not all and (part.count','if all and (part.count','grants'),
    ('surface defaults','s: b",zero:()=>"', 's: b",zero:()="', 'surface'),
    ('local schema','s: b"[\\"record\\","','s: b"[\\"tuple\\","','schema'),
    ('loader prefix','dst[slash]=47','dst[slash]=34','loader'),
    ('module command','h?.command(ext,op,args)','h?.command(op,ext,args)','runtime'),
    ('local handler','b",{moduleEvent:"','b",{moduleEvents:"','event'),
    ('metrics branch','if metrics:', 'if true:', 'mount'),
    ('bundle framing','as_u64(s.len)>>(i*8)','as_u64(s.len)>>(i*4)','digest'),
]

def directed(run,laser,tmp,body,tests):
    results=[]
    path=tmp/'mutant.lsrk'
    wasm=tmp/'mutant.wasm'
    for name,before,after,suite in SEEDS:
        assert before in body,name
        path.write_text(body.replace(before,after,1)+'\n'+tests)
        run(laser,'build',path,'--release','--lean','--target=wasm32','-o',wasm)
        result=json.loads(run('node','oracle/wasm.mjs',wasm,str(tests.count('pub fn test_')),reject=True))
        assert any(test.startswith('laser_test_web_modules_'+suite) for test in result['failures']), (name,result)
        results.append({'edit':name,'rejections':len(result['failures']),'tests':result['failures']})
    return results
