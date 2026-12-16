// Exercise the runner and settled publication arms with generated events.
// This file never labels a generated observation as a browser recording.
import {readFileSync,writeFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
const {fixtures,contract,isMark,sequences}=await import(pathToFileURL(resolve(process.env.RUST_TREE,'web/tests/control-differential/generate.mjs')));
const path=name=>resolve(process.argv[2],name+'.json');
const write=(name,data)=>writeFileSync(path(name),JSON.stringify(data));
const read=name=>JSON.parse(readFileSync(path(name),'utf8'));
const inputs=fixtures();
if(process.argv[3]==='traces'){
    write('fixtures',inputs.map(f=>({...f,source:contract(f)})));
    write('traces',inputs.flatMap(f=>{
        const value=isMark(f.kind)?{checked:true}:{value:f.kind==='select'?'c':f.kind==='text'?'Betaπ':'0.5'};
        const ops=['input','change','bump','write','refuse'];
        if(f.placement==='conditional')ops.push('toggle','toggle');
        if(f.routed)ops.push('away','back');
        const event=op=>{
            if(op==='change'||op==='input')return [{kind:op,...value}];
            if(op==='cancel'||op==='Escape')return [{kind:'abort'}];
            if(op==='down')return [{kind:'gesture'}];
            if(op==='blur')return [{kind:'blur'}];
            return [];
        };
        // Use the upstream singles, pairs, interruptions and six seeds.
        // Only the payloads are synthetic. Keep the older mixed sequence.
        return [['mixed',ops],...sequences(f,6)].map(([seed,steps])=>({
            fixture:f.id,seed,events:steps.map(op=>({op,events:event(op)}))
        }));
    }));
}else{
    const answers=read('answers');
    const seen=new Set(), variants=[];
    const traces=read('traces'), byId=new Map(inputs.map(f=>[f.id,f]));
    if(answers.length!==traces.length)throw Error('missing runner answers');
    for(const [i,frames] of answers.entries()){
        const f=byId.get(traces[i].fixture);
        if(frames.length!==traces[i].events.length+1)throw Error('missing runner frame');
        for(let step=1;step<frames.length;step++){
            const {rebuild:state,route}=frames[step], prev=frames[step-1];
            if(!state || (route===prev.route && JSON.stringify(state)===JSON.stringify(prev.rebuild)))continue;
            const key=JSON.stringify([f.id,route,state]);
            if(seen.has(key))continue;
            seen.add(key);
            variants.push({...f,id:'rebuild-'+variants.length,source:contract(f,state)});
        }
    }
    write('rebuild',variants);
    write('publication-refusals',[]);
}
