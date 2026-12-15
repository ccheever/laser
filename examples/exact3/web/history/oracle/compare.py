"""Report both sets of failures. A matching control does not waive a failure."""
import json
from pathlib import Path

def difference(stock,linked):
    output={}
    for name in ['exact-static-web','exact-web-routes-check']:
        control=stock[name]
        trial=linked[name]
        assert len(control['failures'])==control['failed']
        assert len(trial['failures'])==trial['failed']
        a=set(control['failures'])
        b=set(trial['failures'])
        output[name]=dict(stock_only=sorted(a-b),linked_only=sorted(b-a),both=sorted(a&b),
            stock=[control[k] for k in ['passed','failed','ignored']],
            linked=[trial[k] for k in ['passed','failed','ignored']],
            calls=sum(trial['calls'].values()))
    return output

if __name__=='__main__':
    control=json.loads(Path('stock.json').read_text())
    integration=json.loads(Path('integration.json').read_text())
    assert integration['rust_pin']==control['pin']
    print(json.dumps(difference(control,integration['rung3']),indent=2))
