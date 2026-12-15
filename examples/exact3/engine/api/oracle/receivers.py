"""Log receiver inputs in a private copy. The adapter restores every source."""
from pathlib import Path
import re

sources = [Path('engine/core-engine/src')/(name+'.rs') for name in
           ['lib','lifecycle','drawing','submit','dialogs','viewport']]
sources.append(Path('engine/origin/src/lib.rs'))

# Method numbers in the reference protocol. The K dispatch table must agree.
methods = dict(post=2,post_worker=3,run=4,sync=5,deliver=7,replay_delivery=8,
    resize=11,resize_recorded=12,acknowledge=13,refuse=14,open=16,turns=18,forget_turns=20,
    post_shown=23,live_clock=24,post_deadline=27,acknowledge_dialogs=30,set_presented_dialogs=31,
    resize_with_insets=32,post_session_activity=33,post_viewport=34,open_kept=35,
    resize_with_sample=37,draw_failure=41,acknowledge_canvas=43,refuse_canvas=44)

helper = """
#[doc(hidden)]
pub fn ea_trace_input(id:u32, value:String, result:u32) {
    let bytes=value.as_bytes();
    let text=bytes.iter().map(|b|format!("{b:02x}")).collect::<String>();
    ea_log(format!("request {id} {result} x{text}"));
}
#[doc(hidden)]
pub fn ea_trace_shown(s:&ShownInput)->(&Event,bool){(&s.event,s.secure_at_capture)}
#[doc(hidden)]
pub fn ea_trace_clock(mut clock:Box<dyn FnMut()->f64>)->Box<dyn FnMut()->f64>{
    Box::new(move|| {
        let ms=clock();
        ea_trace_input(24,format!("{}",ms.to_bits()),0);
        ms
    })
}
"""

def instrument(text, splice):
    # Restrict to implementation methods. Skip declarations and private helpers
    # with no self argument. Only the typed receiver interprets the payload.
    pat=r'(?m)^    (?:pub )?fn ('+'|'.join(methods)+r')\(([^;{}]*?)\)\s*(?:->\s*([^;{}]+?))?\s*\{'
    for match in reversed(list(re.finditer(pat,text))):
        name,signature,returns=match.groups()
        if 'self' not in signature: continue
        args=[]
        prepare=''
        for arg in signature.split(','):
            if ':' not in arg: continue
            key,ty=arg.split(':',1)
            key=key.strip().removeprefix('mut ')
            if not key.isidentifier() or key in ('_','engine','_engine'): continue
            if 'FnMut' in ty:
                prepare+=f'let {key}=exact_engine_api::ea_trace_clock({key});'
                continue
            if 'Into<ShownInput>' in ty:
                prepare+=f'let {key}:exact_engine_api::ShownInput={key}.into();'
                args.append(f'exact_engine_api::ea_trace_shown(&{key})')
            elif key=='now_ms' and 'f64' in ty: args.append('now_ms.to_bits()')
            else: args.append('&'+key)
        # A status of 255 identifies a receiver with a different output type.
        outcome='ea_result as u32' if returns=='Verdict' else '255'
        body=prepare+'\nlet ea_args=std::format!("{:?}",('+','.join(args)+'));\n'
        body+='let ea_result=(|| {@body})();\n'
        body+=f'exact_engine_api::ea_trace_input({methods[name]},ea_args,{outcome});\nea_result'
        text=splice(text,match[0][:-1],body,match.start())
    return text
