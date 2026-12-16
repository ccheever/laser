"""Inject test-only Rust answers at the enclosing adapter boundaries.

One executable selects a single substitution by generated binding name.
Each control calls the adapted function on disposable state first. A bad
K return must break the real consumer but not this discarded computation.
"""
from pathlib import Path
import re
from prepare import root,regions

def bounds(text,name):
    match=re.search(r'\bfn '+name+r"(?:<'.>)?\(",text)
    start=text.index('{',match.end())+1
    return match.start(),start,text.index('\n}',start)

def install():
    staged={}
    owners={}
    for stem,names in [('data_library',['inert','share']),('data_arms',['route_test','split']),
                       ('data_split',['shares','boot','chain','runtime','route_module','tab_panel_active_expr','split']),
                       ('eligibility',['data_eligible'])]:
        path=regions/(stem+'.rs')
        pinned=(root/'web/src/regions'/path.name).read_text()
        text=staged[path]=path.read_text()
        for name in names:
            begin,i,j=bounds(text,name)
            header=text[begin:i]
            args=re.findall(r'(?:\(|,)\s*(\w+):\s',header)
            body=text[i:j]
            bindings=set(re.findall(r'split_k::(web_\w+)\(',body))
            if (stem,name)==('data_arms','split'):
                bindings.update(re.findall(r'split_k::(web_\w+)\(',Path('oracle/adapter/move.rs').read_text()))
            if (stem,name) in (('data_library','share'),('data_arms','split')):
                bindings.update(re.findall(r'split_k::(web_\w+)\(',Path('oracle/adapter/semantic.rs').read_text()))
            assert args and bindings,(header,bindings)
            for entry in bindings:
                # Both callers normalize Oxc sites. Replace the enclosing
                # Rust answer at both boundaries for this shared binding.
                if entry in owners:
                    assert entry=='web_split_bindings',entry
                    owners[entry]+=' + '+stem+'::'+name
                else:
                    owners[entry]=stem+'::'+name
            _,a,b=bounds(pinned,name)
            original=pinned[a:b]
            # The staged chain propagates malformed inputs as errors. The
            # original body has an infallible signature on well-formed plans.
            if name=='chain': original='\n    Ok({'+original+'\n    })'
            if (stem,name)==('data_split','split'):
                original=original.replace('for name in chain(plan, index)', 'for name in chain(plan, index)?')
            call=', '.join(args)
            backup=restore=''
            if (stem,name)==('data_arms','split'):
                call=call.replace('modules','&mut modules.clone()')
            if (stem,name)==('data_split','split'):
                call=call.replace('files','&mut files.clone()').replace('import_map','&mut import_map.clone()')
                backup='let saved=census.regions.clone();'
                restore='census.regions=saved;'
            choices=' | '.join('"'+binding+'"' for binding in sorted(bindings))
            adapter='split_candidate_'+name
            mutated='''
    let substitute=std::env::var("SPLIT_RUST").unwrap_or_default();
    if !matches!(substitute.as_str(), '''+choices+''') {
        return '''+adapter+'('+', '.join(args)+''');
    }
    eprintln!("SPLIT-RUST {}",substitute);
    '''+backup+'''
    let _=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| '''+adapter+'('+call+''')));
    '''+restore+'\n'+original
            text=text[:i]+mutated+text[j:]+'\n'+header.replace('fn '+name+'(', 'fn '+adapter+'(').replace(
                'fn '+name+'<','fn '+adapter+'<')+body+'\n}\n'
        path.write_text(text)
    owners['web_split_document']='adapter_document'
    return staged,owners
