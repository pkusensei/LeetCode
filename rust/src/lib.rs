mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn extremum_ratio_sum(nums: Vec<i32>) -> f64 {
    let n = nums.len();
    dfs(&nums, 0, n - 1)
}

fn dfs(nums: &[i32], left: usize, right: usize) -> f64 {
    if left == right {
        return 1.0;
    }
    let mid = left.midpoint(right);
    let len = right - mid;
    let mut res = dfs(nums, left, mid) + dfs(nums, 1 + mid, right);
    let mut pref_min = vec![i32::MAX >> 1; 1 + len];
    let mut pref_max = vec![0; 1 + len];
    let mut sum_min = vec![0.0; 1 + len];
    let mut sum_max = vec![0.0; 1 + len];
    let mut sum_rat = vec![0.0; 1 + len];
    for (idx, &num) in nums[1 + mid..=right].iter().enumerate() {
        pref_min[1 + idx] = num.min(pref_min[idx]);
        pref_max[1 + idx] = num.max(pref_max[idx]);
        sum_min[1 + idx] = sum_min[idx] + 1.0 / f64::from(pref_min[1 + idx]);
        sum_max[1 + idx] = sum_max[idx] + f64::from(pref_max[1 + idx]);
        sum_rat[1 + idx] =
            sum_rat[idx] + f64::from(pref_max[1 + idx]) / f64::from(pref_min[1 + idx]);
    }
    let [mut left_min, mut left_max] = [i32::MAX >> 1, 0];
    let [mut mini, mut maxi] = [0, 0];
    for (_idx, &num) in nums[left..=mid].iter().enumerate().rev() {
        left_min = left_min.min(num);
        left_max = left_max.max(num);
        while mini < len && pref_min[1 + mini] >= left_min {
            mini += 1;
        }
        while maxi < len && pref_max[1 + maxi] <= left_max {
            maxi += 1;
        }
        let low = mini.min(maxi);
        let high = mini.max(maxi);
        // both from left
        res += f64::from(left_max) / f64::from(left_min) * low as f64;
        if maxi > mini {
            // max from left, min from right
            res += f64::from(left_max) * (sum_min[maxi] - sum_min[low]);
        } else {
            // min from left, max from right
            res += (sum_max[mini] - sum_max[maxi]) / f64::from(left_min);
        }
        // both from right
        res += sum_rat[len] - sum_rat[high];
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
    fn basics() {
        let nums: Vec<i32> = vec![3, 7];
        float_eq!(extremum_ratio_sum(nums), 4.33333);
    }

    #[test]
    fn test() {}
}
