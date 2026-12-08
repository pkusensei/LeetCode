mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    let mut prefix = 0;
    let mut suffix: u64 = nums.iter().map(|&v| v as u64).sum();
    let mut min = u64::MAX >> 1;
    let mut res = 0;
    for (i, &num) in nums.iter().enumerate() {
        prefix += num as u64;
        suffix -= num as u64;
        let a = prefix / (1 + i as u64);
        let b = if i < n - 1 {
            suffix / ((n - i) as u64 - 1)
        } else {
            0
        };
        let d = a.abs_diff(b);
        if d < min {
            min = d;
            res = i as i32;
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
