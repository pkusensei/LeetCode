mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn rearrange_array(nums: Vec<i32>, mut k: i64) -> Vec<i32> {
    use std::{collections::BTreeMap, iter};
    let sum: i64 = nums.iter().map(|&v| i64::from(v)).sum();
    if sum < k {
        return nums;
    }
    if sum == k {
        return vec![];
    }
    let mut map = nums.iter().fold(BTreeMap::new(), |mut acc, &v| {
        *acc.entry(i64::from(v)).or_insert(0) += 1;
        acc
    });
    let mut res = vec![];
    while let Some((&num, &f)) = map.range(..k).next_back() {
        k -= num;
        let f = f - 1;
        if f == 0 {
            map.remove(&num);
        } else {
            map.insert(num, f);
        }
        res.push(num as i32);
    }
    if let Some((&num, f)) = map.range(1 + k..).next() {
        k -= num;
        res.push(num as i32);
        let f = f - 1;
        if f == 0 {
            map.remove(&num);
        } else {
            map.insert(num, f);
        }
    }
    if k > 0 {
        return vec![];
    }
    for (num, f) in map {
        res.extend(iter::repeat_n(num as i32, f));
    }
    res
}

pub fn longest_mirror_subsequence(nums: Vec<i32>) -> i32 {
    use std::collections::HashSet;

    let n = nums.len();
    let mut prefix = vec![];
    let mut prev = HashSet::from([(0, 0)]);
    for &num in nums.iter() {
        let mut curr = prev.clone();
        for (sum, len) in prev.iter() {
            let sum = sum + num;
            let len = 1 + len;
            curr.insert((sum, len));
        }
        prefix.push(curr.clone());
        prev = curr;
    }
    prev = HashSet::from([(0, 0)]);
    let mut res = 1;
    for (idx, &num) in nums.iter().enumerate().rev() {
        if idx > 0 {
            for v in &prefix[idx - 1] {
                if prev.contains(v) {
                    res = res.max(1 + 2 * v.1);
                }
            }
        }
        let mut curr = prev.clone();
        for (sum, len) in prev.iter() {
            let sum = sum + num;
            let len = 1 + len;
            if idx > 0 && prefix[idx - 1].contains(&(sum, len)) {
                res = res.max(2 * len);
            }
            curr.insert((sum, len));
        }
        prev = curr;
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
    fn test() {
        assert_eq!(rearrange_array(vec![2, 1, 2, 1], 4), [1, 2, 2, 1])
    }
}
