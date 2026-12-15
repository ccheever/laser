# Reproduce the four inline cfg(test) faults only in test builds.
faults=[
 ('if not visited:', 'if not visited and site==0:'),
 ('while i<stmt:', 'while i<=stmt:'),
 ('if not skip: found=i','if true: found=i'),
 ('if not skip: found=i','if not skip and ca_ancestor(x:, i:, tag: CA_CALL)==0: found=i')
]
def mutate(s,i):
    a,b=faults[i]
    assert s.count(a)==1
    m=s.replace(a,b)
    if i==1:
        m=m.replace('var prior=false','var prior=true').replace(' and ca_later_read(x:, c:, a:):',':')
    return m
