mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn longest_subarray(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    let mut prefix = Vec::with_capacity(n);
    prefix.push(1);
    let mut res = 1;
    for i in 1..n {
        if nums[i - 1] <= nums[i] {
            prefix.push(1 + prefix.last().unwrap_or(&1));
        } else {
            prefix.push(1);
        }
        res = res.max(*prefix.last().unwrap());
    }
    let mut suffix = Vec::with_capacity(n);
    suffix.push(1);
    for i in (0..n - 1).rev() {
        if nums[i] <= nums[1 + i] {
            suffix.push(1 + suffix.last().unwrap_or(&1));
        } else {
            suffix.push(1);
        }
    }
    suffix.reverse();
    if n > 1 {
        res = res.max(1 + prefix[n - 2]).max(1 + suffix[1]);
    }
    for i in 1..n - 1 {
        res = res.max(1 + prefix[i]).max(1 + suffix[i]);
        if nums[i - 1] <= nums[1 + i] {
            res = res.max(1 + prefix[i - 1] + suffix[1 + i]);
        }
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
