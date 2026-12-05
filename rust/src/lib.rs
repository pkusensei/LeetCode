mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn rearrange_array(mut nums: Vec<i32>, mut k: i64) -> Vec<i32> {
    let n = nums.len();
    if n == 1 {
        return if i64::from(nums[0]) == k {
            vec![]
        } else {
            nums
        };
    }
    // put max to last
    nums.select_nth_unstable(n - 1);
    // put min to first
    nums[..n - 1].select_nth_unstable(0);
    for idx in 0..n {
        k -= i64::from(nums[idx]);
        if k == 0 {
            if idx == n - 1 || nums[0] == nums[n - 1] {
                return vec![];
            }
            let i = if nums[idx] < nums[n - 1] { idx } else { 0 };
            nums.swap(i, n - 1);
            break;
        }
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
    fn test() {
        assert_eq!(rearrange_array(vec![4, 2, 2, 2], 6), [2, 2, 4, 2]);
        assert_eq!(rearrange_array(vec![2, 1, 2, 1], 4), [2, 1, 2, 1]);
    }
}
