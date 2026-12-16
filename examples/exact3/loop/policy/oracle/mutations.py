faults = {
    'directory boundary': ('path[s.count]!=47','path[s.count]==47'),
    'bound table': ('if t[n]==4: err=', 'if t[n]!=4: err='),
    'bound order': ('bounds[i]=totals[i]', 'bounds[i]=totals[0]'),
    'retirement': ('and not lo_policy_child(data:, rows: files','and lo_policy_child(data:, rows: files'),
    'link': ('if target==LO_POLICY_MISSING:', 'if target!=LO_POLICY_MISSING:'),
    'ceiling equality': ('t[row+15]>t[row+10]', 't[row+15]>=t[row+10]'),
    'failed read': ('if files[source*4+3]!=0:', 'if files[source*4+3]==0:'),
    'stream refusal': ('return lines!=~as_u64(0)','return lines==~as_u64(0)'),
    'invalid source': ('if lines==~as_u64(0):','if lines!=~as_u64(0):'),
    'public growth': ('if good and op==3:', 'if good and op==7:'),
    'revision reason': ('reason: pt_reason(message)', 'reason: false'),
}
faults.update({
    'schema': ('schema: 6,', 'schema: 4,'),
    'duplicate path': ('prev.count==v.len and', 'prev.count!=v.len and'),
    'blank owner': ('var bad=pt_blank', 'var bad=not pt_blank'),
    'coverage ordering': ('misses[count]=w.pos', 'misses[0]=w.pos'),
    'shared pattern': ('pattern[i]!=42', 'pattern[i]==42'),
    'shared order': ('if z<last:', 'if z>last:'),
    'separator': ('if t[n+11]!=0:', 'if false:'),
    'unit measurements': ('for i in 1..<10:', 'for i in 1..<5:'),
    'package callback': ('as_u64(3+index)', 'as_u64(4+index)'),
    'deduplication': ('if dedup and j>0', 'if false and j>0'),
    'merged permissions': ('table: merged, text:', 'table: main, text:'),
})
faults.update({
    'Unicode path diagnostic': ('else if lo_policy_escaped(codepoint):', 'else if false:'),
    'hex digit': ('hex[c/divisor%16]', 'hex[c/divisor%15]'),
    'ordered observations': ('t[owner+15]+=lines', 't[owner+15]+=lines+1'),
})
faults['calendar spelling']=('return at+as_u32(size)','return at')
