mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
    let n = nums.len();
    let mut pref_n = vec![0; 1 + n];
    let mut pref_c = vec![0; 1 + n];
    for (i, (&v, &c)) in nums.iter().zip(&cost).enumerate() {
        let [v, c] = [v, c].map(i64::from);
        pref_n[1 + i] = v + pref_n[i];
        pref_c[1 + i] = c + pref_c[i];
    }

    let mut dp = vec![i64::MAX >> 1; 1 + n];
    dp[0] = 0;
    for len in 1..=n {
        for i in 0..len {
            let curr = dp[i]
                + pref_n[len] * (pref_c[len] - pref_c[i])
                + i64::from(k) * (pref_c[n] - pref_c[i]);
            dp[len] = dp[len].min(curr);
        }
    }
    dp[n]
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
