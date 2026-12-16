faults = {
    'directory boundary': ('path[s.count]!=47','path[s.count]==47'),
    'bound table': ('if t[n]==4: err=', 'if t[n]!=4: err='),
    'bound order': ('bounds[i]=totals[i]', 'bounds[i]=totals[0]'),
    'retirement': ('and not lo_policy_child(data:, rows: files','and lo_policy_child(data:, rows: files'),
    'link': ('if target==LO_POLICY_MISSING:', 'if target!=LO_POLICY_MISSING:'),
    'ceiling equality': ('t[row+15]>t[row+10]', 't[row+15]>=t[row+10]'),
    'failed read': ('if files[target*4+3]!=0:', 'if files[target*4+3]==0:'),
    'invalid source': ('if lines==~as_u64(0):','if lines!=~as_u64(0):'),
    'public growth': ('if good and op==3:', 'if good and op==7:'),
    'revision reason': ('reason: pt_reason(message)', 'reason: false'),
}
