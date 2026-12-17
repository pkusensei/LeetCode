mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    let mut streak = 1;
    let mut diff = None;
    let mut prefix = vec![(streak, diff)];
    let mut res = 0;
    for i in 1..n {
        let d = nums[i] - nums[i - 1];
        if diff.is_none_or(|v| v == d) {
            streak += 1;
        } else {
            streak = 2;
        }
        diff = Some(d);
        prefix.push((streak, diff));
        res = res.max(1 + streak);
    }
    streak = 1;
    diff = None;
    let mut suffix = vec![(streak, diff)];
    for i in (0..n - 1).rev() {
        let d = nums[1 + i] - nums[i];
        if diff.is_none_or(|v| v == d) {
            streak += 1
        } else {
            streak = 2
        }
        diff = Some(d);
        suffix.push((streak, diff));
        res = res.max(1 + streak);
    }
    suffix.reverse();
    for i in 1..n - 1 {
        let double = nums[1 + i] - nums[i - 1];
        match [prefix[i - 1].1, suffix[1 + i].1] {
            [Some(a), Some(b)] if a == b && a + b == double => {
                res = res.max(1 + prefix[i - 1].0 + suffix[1 + i].0)
            }
            [Some(a), _] if 2 * a == double => res = res.max(2 + prefix[i - 1].0),
            [_, Some(a)] if 2 * a == double => res = res.max(2 + suffix[1 + i].0),
            _ => (),
        }
    }
    res.min(n) as i32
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
