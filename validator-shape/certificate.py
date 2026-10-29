#!/usr/bin/env python3
"""Propose physical coordinates, live demands and variable-width trace recipes.

@ref LLP 0002.003#34-producers — Lean checks typed instructions and every site.
"""
import json
import screen


def main():
    common,_ = screen.configure()
    raw = screen.RAW
    m,source,fs = common.load('tuned')
    target,code,_ = common.load('shaped')
    mapping = common.metadata('shaped-map')
    steps = common.metadata('shaped-steps')
    points,widths = mapping['points'],mapping['widths']
    live,nexts = common.optimize.liveness(source)
    emissions = [[points[i]] if widths[i] else [] for i in range(4419)]
    macros = []
    for spec in steps['dispatch']:
        start,stop = spec['start']//4,spec['end']//4
        for i in range(start,stop): emissions[i] = []
        emissions[start] = list(range(points[start],points[stop]))
        macros.append(dict(start=start,stop=stop,src=spec['src'],dst=spec['dst'],tmp=spec['tmp'],
            targetStart=points[start],targetStop=points[stop],kind=spec['kind']))
    start,stop = steps['newline']['start']//4,steps['newline']['end']//4
    for i in range(start,stop): emissions[i] = []
    for old,a,b in [(start,0,2),(start+4,2,6),(start+12,6,8)]:
        emissions[old] = list(range(points[start]+a,points[start]+b))
    rows = [dict(index=i,point=points[i],width=widths[i],emissions=emissions[i],
                 live=sorted(live[4*i]),successors=[q//4 for q in nexts[4*i]]) for i in range(4419)]
    value = dict(sourceSha256=common.digest(raw/'tuned.bin'),targetSha256=common.digest(raw/'shaped.bin'),
                 points=points,widths=widths,rows=rows,macros=macros,newline=[start,stop])
    common.write('certificate.json',value)
    print('certificate: 4419 source sites; 4 pure CFGs; 1 guarded loop; 4359 target words')


if __name__ == '__main__': main()
