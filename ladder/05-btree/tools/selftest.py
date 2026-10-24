import random, sys
sys.path.insert(0, 'tools')
import oracle
for seed in range(60):
    r = random.Random(seed)
    t = oracle.Tree(); model = {}
    keyspace = r.choice([20, 200, 5000])
    for step in range(3000):
        k = r.randrange(keyspace)
        if r.random() < 0.55:
            v = ('n%d' % r.randrange(9), r.randrange(-5, 5), [])
            assert t.put(k, v) == ('updated' if k in model else 'inserted'); model[k] = v
        else:
            assert t.remove(k) == ('deleted' if k in model else 'missing'); model.pop(k, None)
        if step % 50 == 0:
            t.check()
            assert t.items() == sorted(model.items())
    t.check(); assert t.items() == sorted(model.items())
    h, n = t.stats()
print('selftest ok: 60 seeds x 3000 ops, invariants and contents match a dict model')
