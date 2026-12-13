mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

#[allow(unused_imports)]
use helper::*;

pub fn longest_good_subsequence(nums: Vec<i32>) -> i32 {
    dfs(&nums, 0, 0, &mut HashMap::new())
}

fn dfs(nums: &[i32], idx: usize, prev: i32, memo: &mut HashMap<(usize, i32), i32>) -> i32 {
    if idx >= nums.len() {
        return 0;
    }
    if let Some(&v) = memo.get(&(idx, prev)) {
        return v;
    }
    let skip = dfs(nums, 1 + idx, prev, memo);
    let take = if prev == 0 {
        1 + dfs(nums, 1 + idx, nums[idx], memo)
    } else if P.contains(&(nums[idx] - prev).abs()) {
        1 + dfs(nums, 1 + idx, nums[idx], memo)
    } else {
        0
    };
    let res = skip.max(take);
    memo.insert((idx, prev), res);
    res
}

const M: usize = 10_000_000_usize;
static P: LazyLock<HashSet<i32>> = LazyLock::new(|| {
    let mut sieve = vec![true; 1 + M];
    sieve[..2].fill(false);
    for p in 2..=M.isqrt() {
        if sieve[p] {
            for val in (p * p..=M).step_by(p) {
                sieve[val] = false;
            }
        }
    }
    sieve
        .iter()
        .enumerate()
        .filter_map(|(i, &v)| if v { Some(i as i32) } else { None })
        .collect()
});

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
