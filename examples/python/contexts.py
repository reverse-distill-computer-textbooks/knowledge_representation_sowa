"""Local Horn closure with an immutable, explicitly filtered fact snapshot."""
import sys


def close(local, upstream, imports, rules):
    facts = set(local) | (set(upstream) & set(imports))
    while True:
        additions = {head for body, head in rules if set(body) <= facts}
        if additions <= facts:
            return facts
        facts |= additions


def test():
    # Independent least-model oracle: intersect every satisfying valuation.
    rules = [(('a',), 'b'), (('b', 'c'), 'd'), (('d',), 'a')]
    names = 'abcd'
    subsets = [{name for i, name in enumerate(names) if mask >> i & 1}
               for mask in range(16)]
    for local in subsets:
        for upstream in subsets:
            for imports in subsets:
                seed = local | (upstream & imports)
                models = [m for m in subsets if seed <= m and
                          all(not set(b) <= m or h in m for b, h in rules)]
                assert close(local, upstream, imports, rules) == set.intersection(*models)
    print('4096 scoped closures verified')


if __name__ == '__main__':
    if '--test' in sys.argv:
        test()
    else:
        public = {'catalogued', 'draft'}
        rules = [(('catalogued', 'checked'), 'ready'), (('draft',), 'held')]
        for label, local in [('reading-room', {'checked'}), ('archive', set())]:
            print(label + ': ' + ', '.join(sorted(close(
                local, public, {'catalogued'}, rules))))
