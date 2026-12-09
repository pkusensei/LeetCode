mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
    use itertools::izip;
    use std::collections::{HashMap, HashSet};
    let map = mappings.iter().fold(HashMap::new(), |mut acc, v| {
        let [a, b] = v[..] else { unreachable!() };
        acc.entry(a as u8).or_insert(HashSet::new()).insert(b as u8);
        acc
    });
    let s = s.as_bytes();
    let sub = sub.as_bytes();
    'out: for w in s.windows(sub.len()) {
        for (a, b) in izip!(sub, w) {
            if a == b || map.get(a).is_some_and(|v| v.contains(b)) {
            } else {
                continue 'out;
            }
        }
        return true;
    }
    false
}

#[cfg(test)]
mod tests {

    #[allow(unused_imports)]
    use super::*;

    #[allow(unused_macros)]
    macro_rules! sort_eq {
        ($a:expr, $b:expr) => {{
            let (mut left, mut right) = ($a, $b);
            left.sort_unstable();
            right.sort_unstable();
            assert_eq!(left, right);
        }};
    }

    #[allow(unused_macros)]
    macro_rules! float_eq {
        ($a:expr, $b:expr) => {{
            const _EP: f64 = 1e-5;
            let (left, right) = ($a, $b);
            assert!(
                (left - right).abs() <= _EP,
                "left = {:?}, right = {:?}",
                left,
                right
            );
        }};
    }

    #[test]
    fn basics() {}

    #[test]
    fn test() {}
}
