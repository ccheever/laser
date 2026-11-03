#!/usr/bin/env python3
"""[inferred] Explicit component substitutions on the unchanged 0b control DAGs."""
import collections
import copy
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RAW = ROOT/'raw/ck1k'
ASSUMPTIONS = {
    'partition_inverse_s_each': .9,
    'partition_new_chain_factor': .08,
    'partition_bridge_s': 1.,
    'blocks_positive_factor': .02709875/18.75961625,
    'local_setup_s_removed_per_decision': .32,
    'local_residual_floor_factor': .1,
    'local_opaque_only_blocks_left_unchanged': [927,932],
    'shared_inventory_and_correspondence_s': .65,
    'source_certificate_factor': .20,
    'static_certificate_factor': .15,
    'quote_bridge_s': 1.,
    'dead_chunk_sum_factor': 1.05,
    'dead_remaining_factor': .40,
    'root_decision_factor': .45,
    'demand_decision_factor': .85,
    'line_bridge_s': 1.,
}


def price(g):
    order = []
    degrees = {n: len(v['deps']) for n,v in g.items()}
    successors = collections.defaultdict(list)
    for n,v in g.items():
        for d in v['deps']:
            successors[d].append(n)
    ready = collections.deque(n for n,d in degrees.items() if not d)
    while ready:
        n = ready.popleft(); order.append(n)
        for s in successors[n]:
            degrees[s] -= 1
            if not degrees[s]: ready.append(s)
    assert len(order) == len(g), 'cycle'
    cp, pred = {}, {}
    for n in order:
        p = max(g[n]['deps'], key=lambda d:cp[d], default=None)
        pred[n] = p
        cp[n] = g[n]['kernel_seconds'] + (cp[p] if p else 0)
    final = max(cp,key=cp.get); path = []; n = final
    while n is not None:
        path.append([n,g[n]['kernel_seconds']]); n = pred[n]
    total = sum(v['kernel_seconds'] for v in g.values())
    return {'serial_s':total,'cp_s':cp[final],'max_cp_sum_over_4_s':max(cp[final],total/4),
            'critical_path':list(reversed(path)), 'units':len(g)}


def substitute(g, families, a):
    g = copy.deepcopy(g)
    if 'local' in families or 'quote' in families or 'line' in families:
        g['@inventory'] = {'deps':[],'kernel_seconds':a['shared_inventory_and_correspondence_s']}
    if 'partition' in families:
        deps = [n for n in ['Layout.Dscan.SliceG.blocks','Layout.Dscan.SliceG.order',
                            'Layout.Dscan.SliceG.positions','Layout.Dscan.SliceG.map'] if n in g]
        g['@partition_bridge'] = {'deps':deps,'kernel_seconds':a['partition_bridge_s']}
    for family in ['quote','line']:
        if family in families:
            g['@'+family+'_bridge'] = {'deps':[], 'kernel_seconds':a[family+'_bridge_s']}
    for n,v in list(g.items()):
        if n.startswith('@'): continue
        original = v['kernel_seconds']
        if 'partition' in families:
            if n in ['Layout.Dscan.SliceG.positions_order._proof_1','Layout.Dscan.SliceG.order_positions._proof_1']:
                v['kernel_seconds'] = a['partition_inverse_s_each']
                v['deps'].append('@partition_bridge')
            elif n == 'Layout.Dscan.SliceG.blocks_positive._proof_1':
                v['kernel_seconds'] *= a['blocks_positive_factor']
            elif n == 'Layout.Dscan.SliceG.new_chain._proof_1':
                v['kernel_seconds'] *= a['partition_new_chain_factor']
                v['deps'].append('@partition_bridge')
        if 'local' in families and n.startswith('Layout.Dscan.SliceG.block_') and '._proof_1' in n and not any(n.startswith(f'Layout.Dscan.SliceG.block_{i:04d}.') for i in a['local_opaque_only_blocks_left_unchanged']):
            v['kernel_seconds'] = max(original*a['local_residual_floor_factor'],
                                      original-a['local_setup_s_removed_per_decision'])
            v['deps'].append('@inventory')
        if 'quote' in families:
            if n.startswith('SDscan.Split.Quote.source_checked_') and '._proof_1' in n:
                region = int(n.split('source_checked_')[1].split('.')[0])
                count = 5 if region == 8 else 8
                old_deps = list(v['deps'])
                v['deps'] = []
                v['kernel_seconds'] = .001
                for i in range(count):
                    cut = n+f'@chunk{i}'
                    g[cut] = {'deps':old_deps+['@quote_bridge','@inventory'],
                              'kernel_seconds':original*a['source_certificate_factor']/count}
                    v['deps'].append(cut)
            if n == 'SDscan.static._proof_1':
                old_deps = list(v['deps'])
                v['deps'] = []
                v['kernel_seconds'] = .001
                for i in range(5):
                    cut = n+f'@stage{i}'
                    g[cut] = {'deps':old_deps+['@quote_bridge'],
                              'kernel_seconds':original*a['static_certificate_factor']/5}
                    v['deps'].append(cut)
            if n in ['SDscan.Split.Quote.Dead.checked_first._proof_1','SDscan.Split.Quote.Dead.checked_last._proof_1']:
                count = 35 if 'first' in n else 34
                old_deps = list(v['deps'])
                source = 'SDscan.Split.Quote.source_decode_reserved'
                if source in g: old_deps.append(source)
                v['deps'] = []
                v['kernel_seconds'] = .001
                for i in range(count):
                    cut = n+f'@chunk{i}'
                    g[cut] = {'deps':old_deps+['@inventory'],
                              'kernel_seconds':original*a['dead_chunk_sum_factor']*a['dead_remaining_factor']/count}
                    v['deps'].append(cut)
        if 'line' in families:
            if n.startswith('SDscan.Split.Line.root_chunk_') and '._proof_1' in n:
                v['kernel_seconds'] *= a['root_decision_factor']
                v['deps'].append('@line_bridge')
            if n.startswith('SDscan.Split.Line.demand_chunk_') and '._proof_1' in n:
                v['kernel_seconds'] *= a['demand_decision_factor']
                v['deps'] += ['@line_bridge','@inventory']
    return g


result = {'method':'inferred kernel-only substitutions; no cache acceptance or measured N=4 wall',
          'assumptions':ASSUMPTIONS,'boundaries':{}}
for label in ['layout','dscan']:
    p = ROOT/f'raw/cc0w/{label}-PROFILE.selection-graph.json'
    g = json.loads(p.read_text())
    variants = {'baseline':price(g)}
    for family in ['partition','local','quote','line']:
        if label == 'layout' and family in ['quote','line']:
            variants[family] = price(g)
        else:
            variants[family] = price(substitute(g,{family},ASSUMPTIONS))
    transformed = substitute(g,{'partition','local','quote','line'} if label=='dscan' else {'partition','local'},ASSUMPTIONS)
    variants['combined'] = price(transformed)
    sensitivities = {}
    for setup in [.22,.38]:
        a = {**ASSUMPTIONS,'local_setup_s_removed_per_decision':setup}
        sensitivities[str(setup)] = price(substitute(g,{'partition','local','quote','line'} if label=='dscan' else {'partition','local'},a))
    result['boundaries'][label] = {'source':str(p.relative_to(ROOT)),
        'source_sha256':hashlib.sha256(p.read_bytes()).hexdigest(),
        'scenarios':variants,'local_setup_sensitivity':sensitivities}
    (RAW/(label+'-projected-graph.json')).write_text(json.dumps(transformed,separators=(',',':'))+'\n')
    print(label, {k:{x:round(v[x],3) for x in ['serial_s','cp_s','max_cp_sum_over_4_s']} for k,v in variants.items()})
(RAW/'projections.json').write_text(json.dumps(result,indent=2)+'\n')
