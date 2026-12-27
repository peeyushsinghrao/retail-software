exec(open('/home/user/f1-spike/tests/lib.py').read())
for k, q, c in (('rice', 100, 400), ('oil', 100, 110), ('biscuit', 100, 60), ('salt', 100, 20), ('last', 1, 70)): receive(P(k), q, c)
env.cr.commit(); print('STOCK', {k: onhand(P(k)) for k in ('rice','oil','biscuit','salt','last')})
