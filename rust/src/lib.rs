mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn simulate_array(mut nums: Vec<i32>, k: i32) -> Vec<i32> {
    let n = nums.len();
    for _ in 0..k {
        let mut updated = nums.to_vec();
        for i in 0..n {
            if 0 < i && nums[i - 1] < nums[i] {
                updated[i] += 1;
            }
            if i < n - 1 && nums[i] <= nums[1 + i] {
                updated[i] -= 1;
            }
        }
        nums = updated;
    }
    nums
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
