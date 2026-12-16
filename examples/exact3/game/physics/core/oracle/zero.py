"""Compare runtime f32 extrema with the K envelope functions on all zero pairs."""
def check(run,s,laser,body,lines):
    pairs=[list(map(int,line.split())) for line in lines]
    assert [pair[:2] for pair in pairs]==[[a,b] for a in (0,1<<31) for b in (0,1<<31)]
    trial=body+'\npub fn pc_zero_probe() -> u32:\n'
    for i,(a,b,lo,hi) in enumerate(pairs):
        arguments=f'a: f32_to_f64(f32_from_bits({a})), b: f32_to_f64(f32_from_bits({b}))'
        for op,want in [('min',lo),('max',hi)]:
            trial+=f'\tif f32_to_bits(f64_to_f32(pc_envelope_{op}({arguments})))!={want}: return {i+1}\n'
    (s/'zero.lsrk').write_text(trial+'\treturn 0\n')
    result=run(laser,'run','zero.lsrk','--entry','pc_zero_probe').strip()
    assert result=='0',(result,pairs)
    return pairs
