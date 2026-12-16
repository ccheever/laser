"""Prove each adapter consumes its K result, including after a successful call."""
import re,shutil
from pathlib import Path

def traced(root, work, h):
    shutil.copy(root/'oracle/trace.rs', h)
    src = (work/'tryabi/tryout.rs').read_text()
    def instrument(m):
        name=m[1]
        code=m[0]+' crate::trace::hit();'
        if name=='vocab_run':
            code+='''
    if crate::trace::marked() && st==0 && out_ret==-1 {
        // Either stream can be empty on a retry. The probe needs both.
        info[1]=info[1].max(1);
        info[2]=info[2].max(1);
    }
    if crate::trace::marked() && st==0 && out_ret>=0 {
        dst[0]=b'K';
        err[0]=b'!';
        info[..4].copy_from_slice(&[2,1,1,0]);
        out_ret=1;
    }'''
        elif name=='vocab_views':
            code+='''
    if crate::trace::marked() && st==0 && out_ret>=3 {
        let start=usize::from(kind==1);
        dst[start+1]=dst[start];
    } else if crate::trace::marked() && st==0 && out_ret==2 {
        dst[1]=dst[0];
    }'''
        elif name in {'signature','function','functions','vocab_names','vocab_blocks','vocab_fields','vocab_section','card'}:
            code+='''
    if crate::trace::marked() && st==0 && out_ret>0 {
        let byte=dst[..out_ret as usize].iter_mut().find(|b| b.is_ascii_graphic()).unwrap();
        *byte=if *byte==b'!' {b'?'} else {b'!'};
    }'''
        return code
    src,count=re.subn(r'let st = unsafe \{ laser_cli_(\w+)\([^\n]+;',instrument,src)
    assert count == src.count('pub fn cli_') and count > 0
    (h/'bindings.rs').write_text(src)

# Convert independent Rust types only in the fault builds.
stock={
    'signature':'contract::functions::signature(f)',
    'functions':'contract::functions::functions().into_iter().map(stock_row).collect()',
    'function':'contract::functions::function(name).map(stock_row)',
    'names':'crate::raw_functions::reference_names(call)',
    'section':'crate::vocab::card::stock_rules()',
    'overrides':'Overrides(crate::vocab::card::stock_overrides())',
    'function_lines':'crate::vocab::card::function_lines()',
    'tag_lines':'crate::vocab::card::tag_lines().into_iter().map(|t| TagLine{tags:t.tags,attrs:t.attrs,events:t.events}).collect()',
    'steps':'crate::vocab::card::steps()',
    'operations':'crate::vocab::card::operations()',
    'part_calls':'crate::vocab::card::part_calls()',
    'hows':'crate::vocab::card::hows().into_iter().map(|h| How{title:h.title,rule:h.rule,kind:h.kind,code:h.code}).collect()',
    'card':'crate::vocab::whole_card()',
    'concepts':'crate::original::concepts().into_iter().map(|c| Concept{name:c.name,title:c.title,names:c.names,answer:c.answer}).collect()',
    'contract':'crate::original::Concept{name:self.name,title:self.title,names:self.names.clone(),answer:self.answer}.contract()',
}

def wrap(m):
    head,name,body=m[1],m[3],m[4]
    if name not in stock:return m[0]
    result=head.split(" -> ",1)[1].rsplit("{",1)[0]
    # The original function body runs twice with identical inputs. In
    # the control the second K answer is discarded for the Rust value.
    return head+'''
        if std::env::args().nth(1).as_deref()==Some("'''+name+'''"){return Default::default();}
        let mut invoke=|| -> '''+result+''' {'''+body+'''};
        let _guard=crate::RequireK(crate::trace::Trace::start());
        let ordinary=invoke();
        crate::trace::mark(true);
        let altered=invoke();
        crate::trace::mark(false);
        let altered=if std::env::args().nth(1).as_deref()==Some("stock-'''+name+'''") {
            '''+stock[name]+'''
        } else { altered };
        '''+('if !ordinary.is_empty()' if name=='contract' else '')+''' {
            assert_ne!(format!("{ordinary:?}"),format!("{altered:?}"),"discarded K answer for '''+name+'''");
        }
        ordinary
    }'''

def check(root,work,rust,run,report):
    h=work/'sections/cli/src'
    probes=h/'probes'
    probes.mkdir(exist_ok=True)
    traced(root,work,h)
    shutil.copy(root/'oracle/bypass.rs',h)
    shutil.copy(root/'oracle/adapter/views.rs',probes)
    for name in ['card.md','concepts.md']:shutil.copy(rust/'contract/cli/src/vocab'/name,probes)
    shutil.copy(work/'h/cli/src/raw_functions.rs',h)
    src=(rust/'contract/cli/src/vocab.rs').read_text().replace('mod card;', 'pub mod card;')
    (h/'vocab.rs').write_text(src+'\npub fn projected()->Vec<String>{card::projected()}\npub fn whole_card()->String{card::card()}\n')
    card=rust/'contract/cli/src/vocab/card.rs'
    (h/'vocab/card.rs').write_text(card.read_text()+'\n'+(root/'oracle/sections.rs').read_text()+'''
pub fn stock_rules()->&'static str {section("rules")}
pub fn stock_overrides()->Vec<(String,String)> {
    overrides().into_iter().map(|(a,b)|(a.into(),b.into())).collect()
}
''')
    names=[]
    for file in ['functions','card','concepts']:
        source=(root/'oracle/adapter'/(file+'.rs')).read_text()
        if file=='functions':
            original=(rust/'contract/cli/src/functions.rs').read_text()
            header=original[:original.index('/// The grammar,')]+original[original.index('/// One row'):original.index("/// The roster's signature:")]
            source=header+source.replace('#[cfg(test)]','').replace('fn names(','pub fn names(').replace('fn copied(','pub fn copied(')
            source+='''
fn stock_row(f: contract::functions::Function)->Function {
    Function{name:f.name,signature:f.signature,rows:f.rows.into_iter().map(|r|Row{call:r.call,rule:r.rule,example:r.example}).collect()}
}
'''
        source=re.sub(r'((?:pub )?struct (?:Concept|Overrides|TagLine|How)\b)',r'#[derive(Debug)]\n\1',source)
        funcs=re.findall(r'\bfn (\w+)\(',source)
        names.extend(n for n in funcs if n in stock)
        assert set(funcs)-set(stock)<={'copied','decode','keys','get','fields','stock_row'}
        source=re.sub(r'(^([ ]*)(?:pub )?fn (\w+)\([^{}]*?\)[^{]*?\{)(.*?)\n\2\}',wrap,source,flags=re.S|re.M)
        ((h if file=='functions' else probes)/(file+'.rs')).write_text(source)
    assert sorted(names)==sorted(stock)
    run(2,'rustc','--edition=2021','-Adead_code','-Aunused_imports','-Aunused_mut','-Cpanic=abort','-O','sections/cli/src/bypass.rs','-L','.','-lstatic=tryout','@commands.args','-o','private_bypass')
    run(2,'./private_bypass')
    for name in names:
        run(2,'./private_bypass',name,early=True)
        run(2,'./private_bypass','stock-'+name,early=True)
    report['private_bypasses']=len(names)
    report['private_stock_substitutions']=names
