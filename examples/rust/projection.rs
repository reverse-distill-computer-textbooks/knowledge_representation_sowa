//! Existential projection of flat binary atoms; '?' prefixes a variable.
use std::collections::BTreeMap;
type Atom<'a> = (&'a str, &'a str, &'a str);

fn projects<'a>(query: &[Atom<'a>], facts: &[Atom<'a>]) -> bool {
    fn visit<'a>(query: &[Atom<'a>], facts: &[Atom<'a>], env: &BTreeMap<&'a str, &'a str>) -> bool {
        let Some((&(pred, lhs, rhs), tail)) = query.split_first() else { return true; };
        facts.iter().any(|&(tag, a, b)| {
            if pred != tag { return false; }
            let mut next = env.clone();
            [(lhs, a), (rhs, b)].into_iter().all(|(t, v)| {
                if t.starts_with('?') {
                    *next.entry(t).or_insert(v) == v
                } else {
                    t == v
                }
            }) && visit(tail, facts, &next)
        })
    }
    visit(query, facts, &BTreeMap::new())
}

fn main() {
    let f = [("owns", "mia", "lamp"), ("stores", "mia", "lamp"), ("owns", "sol", "kettle")];
    for (label, q) in [
        ("shared owner and item", &[("owns", "?person", "?item"), ("stores", "?person", "?item")][..]),
        ("self-ownership", &[("owns", "?x", "?x")][..]),
    ] {
        println!("{label}: {}", if projects(q, &f) { "yes" } else { "no" });
    }
}

#[test]
fn compare_direct_assignments() {
    let edges = [("walk", "a", "a"), ("walk", "a", "b"), ("walk", "b", "a"), ("walk", "b", "b")];
    for mask in 0..16 {
        let f: Vec<_> = edges.iter().enumerate()
            .filter_map(|(i, &e)| (mask & (1 << i) != 0).then_some(e)).collect();
        let mutual = edges.iter().any(|&(p, a, b)| f.contains(&(p, a, b)) && f.contains(&(p, b, a)));
        let reflexive = ["a", "b"].into_iter().any(|a| f.contains(&("walk", a, a)));
        assert_eq!(projects(&[("walk", "?x", "?y"), ("walk", "?y", "?x")], &f), mutual);
        assert_eq!(projects(&[("walk", "?x", "?x")], &f), reflexive);
        assert!(projects(&[], &f));
        assert_eq!(projects(&[("walk", "a", "b")], &f), f.contains(&("walk", "a", "b")));
    }
}
