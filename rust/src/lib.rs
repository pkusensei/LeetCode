mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn count_pairs(nums: Vec<i32>, d: i32) -> i64 {
    use std::collections::HashMap;

    let mut map = HashMap::new();
    for (i, &num) in nums.iter().enumerate() {
        let dsum = {
            let mut x = num;
            let mut v = 0;
            while x > 0 {
                v += x % 10;
                x /= 10;
            }
            v
        };
        map.entry(dsum).or_insert(vec![]).push(i);
    }
    let mut res = 0;
    for v in map.values() {
        for left in v {
            let right = left + d as usize;
            let i = v.partition_point(|&v| v < right);
            res += v.len() - i;
        }
    }
    res as _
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
