"""Convert each logged debug fixture to the public Event wire shape."""
import json
import re
import sys

for line in sys.stdin:
    if '|shown ' not in line:
        sys.stdout.write(line)
        continue
    caller, value = line.rstrip().split('|shown ')
    secure, name, rest = value.split(' ',2)
    assert secure == '0'
    payload = {k:int(v) for k,v in re.findall(r'(node|revision|generation|request): (\d+)',rest)}
    if name in ('Submit','Native'):
        payload['target'] = {k:payload.pop(k) for k in ('node','revision','generation')}
    if name == 'Native':
        payload['kind'] = re.search(r'kind: (\w+)',rest)[1]
        payload['value'] = json.loads(rest.split('value: ')[1][:-2])
    if name == 'Text':
        payload['text'] = json.loads(rest.split('text: ')[1][:-2])
    print(caller+'|shown '+json.dumps({name:payload},separators=(',',':')))
