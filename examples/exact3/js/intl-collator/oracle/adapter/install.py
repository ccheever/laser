p=dest/'src/lib.rs'
text=p.read_text()
decls=text[text.index('#[derive'):text.index('impl Default')]
p.write_text(header+decls+(adapter/'catalogue.rs').read_text()+text[text.index('#[cfg(test)]'):])

# Compare the actual Rust += operator with a forced miss at u64::MAX.
# These flags are independent. In particular a release build can check overflow.
counter=work/'rollover'
e['counter_profiles']=[]
for checks in ('yes','no'):
    for debug in ('yes','no'):
        run('rustc','--edition=2021','-O','-C','overflow-checks='+checks,'-C','debug-assertions='+debug,
            'oracle/rollover.rs','-L',work,'-l','static=jc','-o',counter,
            env=dict(os.environ,COLLATOR=str(ref/'examples/collator.inc')))
        assert run(counter,checks,cwd=ref).strip()=='rollover ok'
        e['counter_profiles'].append(dict(overflow_checks=checks,debug_assertions=debug))
print('counter profiles',len(e['counter_profiles']),flush=True)
