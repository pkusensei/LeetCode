mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn balanced_splits(s: String, queries: Vec<String>) -> Vec<i32> {
    use itertools::{Itertools, chain};

    let mut first = [None; 26];
    let mut last = [None; 26];
    for (i, b) in s.bytes().enumerate() {
        let bi = usize::from(b - b'a');
        first[bi].get_or_insert(i);
        last[bi] = Some(i);
    }
    let ids = chain!(first, last)
        .filter_map(|x| x)
        .sorted_unstable()
        .collect_vec();
    let mut res = vec![];
    let mut memo = [[-1; 26]; 26];
    for q in queries.iter() {
        let &[a, b] = q.as_bytes() else {
            unreachable!()
        };
        if memo[usize::from(a - b'a')][usize::from(b - b'a')] > -1 {
            res.push(memo[usize::from(a - b'a')][usize::from(b - b'a')]);
            continue;
        }
        let curr = ids
            .iter()
            .filter(|&&i| (a..=b).contains(&s.as_bytes()[i]))
            .copied()
            .collect_vec();
        let k = curr.len() / 2;
        let v = if k == 0 {
            0
        } else if curr[k - 1] < curr[k] {
            curr[k - 1] as i32
        } else {
            -1
        };
        memo[usize::from(a - b'a')][usize::from(b - b'a')] = v;
        res.push(v);
    }
    res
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
