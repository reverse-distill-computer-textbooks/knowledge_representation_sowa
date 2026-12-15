//! Local Horn closure with an immutable, explicitly filtered fact snapshot.
use std::collections::BTreeSet;

fn close<T: Copy + Ord>(
    local: &BTreeSet<T>, upstream: &BTreeSet<T>, imports: &BTreeSet<T>,
    rules: &[(&[T], T)],
) -> BTreeSet<T> {
    let mut facts = local.clone();
    facts.extend(upstream.intersection(imports).copied());
    loop {
        let before = facts.len();
        for (body, head) in rules {
            if body.iter().all(|x| facts.contains(x)) {
                facts.insert(*head);
            }
        }
        if facts.len() == before { return facts; }
    }
}

fn main() {
    let upstream = BTreeSet::from(["catalogued", "draft"]);
    let imports = BTreeSet::from(["catalogued"]);
    let rules: &[(&[&str], &str)] =
        &[(&["catalogued", "checked"], "ready"), (&["draft"], "held")];
    for (label, local) in [("reading-room", BTreeSet::from(["checked"])),
                           ("archive", BTreeSet::new())] {
        let rows: Vec<_> = close(&local, &upstream, &imports, rules).into_iter().collect();
        println!("{label}: {}", rows.join(", "));
    }
}

#[test]
fn compare_all_models() {
    let rules: &[(&[char], char)] = &[(&['a'], 'b'), (&['b', 'c'], 'd'), (&['d'], 'a')];
    let subsets: Vec<BTreeSet<char>> = (0..16).map(|m| {
        "abcd".chars().enumerate().filter_map(|(i, c)| (m & (1 << i) != 0).then_some(c)).collect()
    }).collect();
    for local in &subsets {
        for upstream in &subsets {
            for imports in &subsets {
                let mut seed = local.clone();
                seed.extend(upstream.intersection(imports).copied());
                let mut common = BTreeSet::from(['a', 'b', 'c', 'd']);
                for model in &subsets {
                    if seed.is_subset(model) && rules.iter().all(|(b, h)|
                        !b.iter().all(|x| model.contains(x)) || model.contains(h))
                    {
                        common.retain(|x| model.contains(x));
                    }
                }
                assert_eq!(close(local, upstream, imports, rules), common);
            }
        }
    }
}
