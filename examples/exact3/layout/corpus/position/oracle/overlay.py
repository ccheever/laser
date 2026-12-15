from families import *
import runpy

plan=runpy.run_path('position/oracle/domains.py')['plan']
trees=[
    ('place_space','controls','let mut children = boxes();','root','cases',200),
    ('static_alignment','run_ends','let positioned = Node','root','cases',384),
    ('static_position','static_positions','let (text, mut children, into_span)','root','cases',360),
]

def custom(m,s,record,native):
    s=replace_trees('position',trees,m,s,record,native)
    if m=='place_space':
        if record:
            s=s.replace('in controls().into_iter().enumerate()', 'in controls().into_iter().take(200).enumerate()')
            at=s.index('let mut cases = Vec::new();',s.index('fn product('))
            s=s[:at]+'''for (i,p) in patterns.iter().enumerate(){println!("{}",serde_json::json!(["expanded",i,p]));}
'''+s[at:]
        else:
            a=s.index('let mut patterns: Vec<String>')
            b=s.index('for lc_params',a)
            c=s.index('let group=',b)
            d=s.index('for lc_params',c)
            e=s.index('let group=',d)
            f=s.index('let mut cases = Vec::new();',e)
            s=s[:a]+'''let mut patterns:Vec<_>=(0..22).map(stored_pattern).collect();
'''+s[b:c]+'''let start=22+10*lc_params[0] as u32;
            patterns.extend((start..start+10).map(stored_pattern));
            }
            patterns.extend((62..94).map(stored_pattern));
'''+s[d:e]+'''let start=94+14*lc_params[0] as u32;
            patterns.extend((start..start+14).map(stored_pattern));
            }
            patterns.extend((136..138).map(stored_pattern));
'''+s[f:]
            s=s.replace('let pattern=(&patterns).into_iter().nth(lc_params[0] as usize).unwrap();',
                        'let Some(pattern)=patterns.get(lc_params[0] as usize) else{break};')
            s=s[:s.index('fn drawn(')]+Path('position/oracle/adapter.rs').read_text()+s[s.index('/// Where a group'):]
            if native:
                s=s.replace('fn stored_pattern(index:u32)->String{','fn stored_pattern(index:u32)->String{if crate::skip("pattern"){return String::new();}')
    if m=='static_position' and not record:
        a=s.index('let mut tape=[0;1024];')
        bridge=s[a:s.index('cases.push(',a)]
        for token in ['let (text, mut children, _) = content();','let mut positioned = Node']:
            a=s.index(token)
            s=s[:a]+bridge+s[s.index('cases.push(',a):]
    return s

def install(src,original):
    install_group(src,original,'position',plan,custom)
