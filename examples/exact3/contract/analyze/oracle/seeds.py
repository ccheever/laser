"""The four injected faults from the original inline reread test."""
faults=[
 ('if not visited:', 'if not visited and site==0:'),
 ('if w[h+1]!=0 and t>=CA_LET and t<CA_CALL:',
  'if t==CA_ASSIGN:\n              let early=ca_append_history(x:, edit w:, h:, node: stmt, guard: w[h])\n            if w[h+1]!=0 and t>=CA_LET and t<CA_CALL:'),
 ('if not skip: found=i','if true: found=i'),
 ('if not skip: found=i','if not skip and ca_ancestor(x:, i:, tag: CA_CALL)==0: found=i')
]
def mutate(s,i):
    a,b=faults[i]
    assert s.count(a)==1
    if i==1:
        s=s.replace(" and ca_later_read(x:, c:, a:):",":")
    return s.replace(a,b)
