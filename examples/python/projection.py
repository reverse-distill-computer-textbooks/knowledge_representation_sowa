"""Existential projection of flat binary atoms; '?' prefixes a variable."""
import sys


def projects(query, facts):
    def visit(i, env):
        if i == len(query):
            return True
        pred, lhs, rhs = query[i]
        for tag, a, b in facts:
            if tag != pred:
                continue
            next_env = env.copy()
            for term, value in ((lhs, a), (rhs, b)):
                if term.startswith('?'):
                    if next_env.setdefault(term, value) != value:
                        break
                elif term != value:
                    break
            else:
                if visit(i + 1, next_env):
                    return True
        return False
    return visit(0, {})


def test():
    edges = [('walk', a, b) for a in 'ab' for b in 'ab']
    q1 = [('walk', '?x', '?y'), ('walk', '?y', '?x')]
    q2 = [('walk', '?x', '?x')]
    for mask in range(16):
        facts = {e for i, e in enumerate(edges) if mask >> i & 1}
        assert projects(q1, facts) == any(
            ('walk', a, b) in facts and ('walk', b, a) in facts for a in 'ab' for b in 'ab')
        assert projects(q2, facts) == any(('walk', a, a) in facts for a in 'ab')
        assert projects([], facts)
        assert projects([('walk', 'a', 'b')], facts) == (('walk', 'a', 'b') in facts)
    print('64 graph projection checks verified')


if __name__ == '__main__':
    if '--test' in sys.argv:
        test()
    else:
        f = [('owns', 'mia', 'lamp'), ('stores', 'mia', 'lamp'), ('owns', 'sol', 'kettle')]
        print('shared owner and item:', 'yes' if projects(
            [('owns', '?person', '?item'), ('stores', '?person', '?item')], f) else 'no')
        print('self-ownership:', 'yes' if projects([('owns', '?x', '?x')], f) else 'no')
