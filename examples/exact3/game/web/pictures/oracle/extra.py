# Re-run catalogue refusal and consumption assertions against the actual adapter.
with (crate/'src/lib.rs').open('a') as f:
    f.write(f'\n#[cfg(test)] #[path="{oracle}/harvest.rs"] mod port_oracle;\n')
cargo('test','--lib','port_oracle::harvest')
assert Path(env['VECTORS']).read_bytes()==(oracle/'vectors.lsrk').read_bytes()
