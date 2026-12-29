mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, score: Vec<i32>) -> i32 {
    let n = n as usize;
    let mut pre = vec![0; n];
    for e in edges {
        let [a, b] = [0, 1].map(|i| e[i] as usize);
        pre[b] |= 1 << a;
    }
    let full = 1 << n;
    let mut dp = vec![-1; full];
    dp[0] = 0;
    for mask in 0..full {
        if dp[mask] == -1 {
            continue;
        }
        let pos = 1 + mask.count_ones() as i32;
        for next in 0..n {
            if mask & (1 << next) > 0 || mask & pre[next] != pre[next] {
                continue;
            }
            let nmask = mask | (1 << next);
            dp[nmask] = dp[nmask].max(dp[mask] + pos * score[next]);
        }
    }
    dp[full - 1]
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
