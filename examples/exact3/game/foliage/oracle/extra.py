baked('k')
assert evidence['baked_registration']['rust']==evidence['baked_registration']['k']
frames('k')
assert evidence['frames']['rust']==evidence['frames']['k']
(crate/'examples').mkdir(exist_ok=True)
shutil.copyfile(oracle/'byte_inputs.rs',crate/'examples/port_inputs.rs')
counts=list(map(int,cargo('run','--quiet','--example','port_inputs').split()))
a,b,c,d=counts
assert a>=1_000_000 and c>=1_000_000 and 0<b<a and 0<d<c
evidence['byte_inputs']={'fl_shader':dict(total=a,accepted=b,refused=a-b),
                         'fl_source':dict(total=c,accepted=d,refused=c-d)}
print(evidence['byte_inputs'])
