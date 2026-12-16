"""Negative controls for the exact inputs exercised by storage_contract.

The substitution must pass the ordinary value assertions. Only the
independent accounting at the Rust binding should reject it.
"""
def write(expr):
    return f'let answer={expr}; dst[..answer.len()].copy_from_slice(answer.as_bytes()); answer.len() as _'

# Rust expressions for the output, or the projected first host effect for
# entries for which Rust has no distinct public function.
answers={
    'capture_row':'2',
    'log_name':write('format!("{}.json",std::str::from_utf8(stem).unwrap())'),
    'segments':'plan[0]=length; plan[2]=length; 0',
    'time':'''let ns=(seconds as i128 * 1_000_000_000+nanos as i128)*if before {-1} else {1};
        r[1]=(ns.div_euclid(1_000_000_000) as u64)^(1u64<<63);
        r[5]=ns.rem_euclid(1_000_000_000) as u64; 0''',
    'minimum':'32 * 1024 * 1024 * 1024',
    'same_volume':'parent == child',
    'route':write('format!("Cargo target directory\\0{}",std::str::from_utf8(target).unwrap())'),
    'debug':write('format!("{:?}",std::path::Path::new(std::str::from_utf8(raw).unwrap()))'),
    'report':'''let n=s[8] as usize;
        dst[0]=s[4] as u8; dst[1..=n].copy_from_slice(&listing[..n]); dst[n+1]=0;
        header[0]=n as u64+2; header[0]''',
    'destinations':write('stock_destinations()'),
    'message':write('format!("hourly-log: {}: {}",std::str::from_utf8(path).unwrap(),std::str::from_utf8(reason).unwrap())'),
    'filename':write('format!("{}.log",std::str::from_utf8(text).unwrap().replace(\'%\',"%25").replace(\'/\',"%2F"))'),
    'failure_log':write('format!("{}{}",std::str::from_utf8(prefix).unwrap(),std::str::from_utf8(log).unwrap())'),
    'step':'state[0]=2; state[1]=1; state[3]=1; state[4]=30; state[11]=4; state[13]=1; state[14]=bytes.len() as u64; state[16]=3; 2',
}

def instrument(name,args,bit):
    body=answers[name.removeprefix('lo_storage_')]
    return f'''
        #[cfg(test)]
        if std::env::var("LO_STORAGE_ANSWER").as_deref()==Ok("{name}") {{
            return Ok({{ {body} }});
        }}
        let answer=binding::{name}({args});
        #[cfg(test)]
        if answer.is_ok() {{ VISITS.with(|v|v.set(v.get() | (1u64 << {bit}))); }}
        answer
    }}'''

def witness(entries):
    assert 0<len(entries)<64
    return f'''
    #[cfg(test)]
    std::thread_local! {{ static VISITS: std::cell::Cell<u64> = const {{std::cell::Cell::new(0)}}; }}
    #[cfg(test)]
    fn check_visits() {{
        VISITS.with(|v|assert_eq!(v.get(),(1u64<<{len(entries)})-1,"missing K result"));
    }}
    '''
