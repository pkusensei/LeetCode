mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

use std::collections::HashMap;

#[allow(unused_imports)]
use helper::*;

pub fn valid_arrangement(pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let mut adj = pairs.iter().fold(HashMap::new(), |mut acc, p| {
        acc.entry(p[0]).or_insert(vec![]).push(p[1]);
        acc
    });
    let start = find_start(&pairs).unwrap_or(pairs[0][0]);
    let mut path = vec![];
    dfs(&mut adj, start, &mut path);
    path.reverse();
    path.windows(2).map(|w| w.to_vec()).collect()
}

fn dfs(adj: &mut HashMap<i32, Vec<i32>>, node: i32, path: &mut Vec<i32>) {
    while let Some(v) = adj.get_mut(&node)
        && let Some(next) = v.pop()
    {
        dfs(adj, next, path);
    }
    path.push(node);
}

fn find_start(pairs: &[Vec<i32>]) -> Option<i32> {
    let degrees = pairs.iter().fold(HashMap::new(), |mut acc, p| {
        *acc.entry(p[0]).or_insert(0) += 1;
        *acc.entry(p[1]).or_insert(0) -= 1;
        acc
    });
    degrees
        .into_iter()
        .find_map(|(node, f)| if f == 1 { Some(node) } else { None })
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
