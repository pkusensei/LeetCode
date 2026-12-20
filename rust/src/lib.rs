mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn count_good_arrays(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    let mut res = 0;
    let mut memo = vec![[-1; 101]; n];
    for v in 1..=nums[0] as usize {
        res = (res + dfs(&nums, 1, v, &mut memo)) % M
    }
    res
}

const M: i32 = 1_000_000_007;
fn dfs(nums: &[i32], idx: usize, prev: usize, memo: &mut [[i32; 101]]) -> i32 {
    if idx >= nums.len() {
        return 1;
    }
    let upper = (nums[idx] as usize).min(1 + prev);
    if 1 + upper < prev {
        return 0;
    }
    let lower = 1.max(prev - 1);
    if memo[idx][prev] > -1 {
        return memo[idx][prev];
    }
    let mut res = 0;
    for v in lower..=upper {
        if v.abs_diff(prev) <= 1 {
            res = (res + dfs(nums, 1 + idx, v, memo)) % M
        }
    }
    memo[idx][prev] = res;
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
    fn basics() {
        let nums: Vec<i32> = vec![100, 1, 2];
        assert_eq!(count_good_arrays(nums), 4);
    }

    #[test]
    fn test() {}
}
