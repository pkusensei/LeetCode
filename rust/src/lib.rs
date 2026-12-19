mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn max_score(events: Vec<Vec<i32>>, transition_cost: Vec<Vec<i32>>, decay: Vec<i32>) -> i64 {
    let n = events.len();
    let mut memo = vec![vec![[i64::MIN >> 1; 3]; n]; n];
    let mut res = i64::MIN;
    for (i, &v) in events[0].iter().enumerate() {
        res = res.max(i64::from(v) + dfs(&events, &transition_cost, &decay, 1, i, 0, &mut memo))
    }
    res
}

fn dfs(
    events: &[Vec<i32>],
    transision: &[Vec<i32>],
    decay: &[i32],
    idx: usize,
    prev: usize,
    k: usize,
    memo: &mut [Vec<[i64; 3]>],
) -> i64 {
    if idx >= events.len() {
        return 0;
    }
    if memo[idx][k][prev] > i64::MIN >> 1 {
        return memo[idx][k][prev];
    }
    let mut res = i64::MIN >> 1;
    for (curr, &num) in events[idx].iter().enumerate() {
        let v = if curr == prev {
            dfs(events, transision, decay, 1 + idx, curr, 1 + k, memo)
                - (1 + k as i64) * i64::from(decay[curr])
        } else {
            dfs(events, transision, decay, 1 + idx, curr, 0, memo)
                - i64::from(transision[prev][curr])
        };
        res = res.max(i64::from(num) + v);
    }
    memo[idx][k][prev] = res;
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
