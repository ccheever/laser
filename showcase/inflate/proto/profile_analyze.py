"""Exclusive sampled leaves, attributed by atos inline frames at representative PC.

macOS sample groups PCs: its first PC represents each group, so phase assignment
is an estimate. Raw groups and exact counts remain in profile-*.txt.
"""
from collections import Counter
import json
from pathlib import Path
import re
import subprocess
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
BUILD = ROOT.parent/'_src/a1/build'
REC = HERE/'recorded'
BINARY = BUILD/'proto-profile'

def main():
    symbols = {}
    nm = subprocess.check_output(['xcrun','llvm-nm','--defined-only',str(BINARY)],text=True)
    for line in nm.splitlines():
        m = re.match(r'([0-9a-f]+) [tT] _(\S+)',line)
        if m:
            symbols[m[2]] = int(m[1],16)
    cache = {}
    def phase(fn,offset):
        key = fn,offset
        if key in cache:
            return cache[key]
        frames = subprocess.check_output(['atos','-o',str(BINARY),'-arch','arm64','-i',hex(symbols[fn]+offset)],text=True)
        names = [line.split(' (in ')[0] for line in frames.splitlines() if ' (in ' in line]
        if 'build_table' in names or 'dynamic' in names:
            kind = 'tables'
        elif 'match' in names:
            kind = 'carried/exact matches'
        elif 'copy_bytes' in names and 'message' not in names:
            kind = 'history update'
        elif 'copy16' in names or 'store64' in names or 'copy_bytes' in names:
            kind = 'match/stored copies'
        else:
            kind = 'decode/control'
        cache[key] = kind
        return kind
    report = []
    for cell in ['control','dispatch','ready-base','ready1m','ready3m','dictionary-test']:
        nodes,stack = [],[]
        graph = (REC/f'profile-{cell}.txt').read_text().split('Call graph:\n',1)[1].split('\nTotal number',1)[0]
        for line in graph.splitlines():
            m = re.match(r'^([ +!|:\t]*)(\d+) (.+)',line)
            if not m:
                continue
            depth,count,text = len(m[1]),int(m[2]),m[3]
            while stack and stack[-1]['depth'] >= depth:
                stack.pop()
            n = {'depth':depth,'count':count,'children':0,'text':text,'parent':stack[-1] if stack else None}
            if stack:
                stack[-1]['children'] += count
            stack.append(n); nodes.append(n)
        totals = Counter()
        for node in nodes:
            own = node['count']-node['children']
            if own <= 0:
                continue
            m = re.match(r'(\S+)\s+\(in proto-profile\)(?:\s+\+\s*(\d+))?',node['text'])
            if not m or m[1] not in symbols or m[1] in ['main','read_file']:
                continue
            kind = phase(m[1],int(m[2] or 0))
            # Attribute out-of-line symbol calls inside dynamic headers to setup.
            parent = node['parent']
            while parent:
                pm = re.match(r'(\S+)\s+\(in proto-profile\)(?:\s+\+\s*(\d+))?',parent['text'])
                if pm and pm[1] in symbols and phase(pm[1],int(pm[2] or 0)) == 'tables':
                    kind = 'tables'; break
                parent = parent['parent']
            totals[kind] += own
        total = sum(totals.values())
        assert total > 0
        report.append({'cell':cell,'recognized_candidate_leaf_samples':total,'samples':dict(totals),
                       'percent':{k:100*v/total for k,v in totals.items()}})
    (REC/'profile-summary.json').write_text(json.dumps(report,indent=2)+'\n')
    names = ['tables','decode/control','match/stored copies','carried/exact matches','history update']
    lines = ['[inferred] Phase shares of recognized candidate leaf samples; first PC represents each grouped sample.',
      '[observed] Three-second captures at 1 ms; driver state restore/verification excluded from these shares.',
      '', '| Cell | samples | '+ ' | '.join(names)+' |','|---|---:|'+ '---:|'*len(names)]
    for r in report:
        lines.append('| '+r['cell']+' | '+str(r['recognized_candidate_leaf_samples'])+' | '+' | '.join(f"{r['percent'].get(k,0):.1f}%" for k in names)+' |')
    (REC/'profile-table.md').write_text('\n'.join(lines)+'\n')
    print('\n'.join(lines))

if __name__ == '__main__':
    main()
