mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

#[allow(unused_imports)]
use helper::*;

pub fn sort_array(mut nums: Vec<i32>, pre: Vec<i32>, cost: Vec<i32>) -> i32 {
    let mask = encode(&nums);
    let mut heap = BinaryHeap::from([(Reverse(0), mask, nums.clone())]);
    let mut costs = HashMap::from([(mask, 0)]);
    nums.sort_unstable();
    let target = encode(&nums);
    while let Some((Reverse(dist), mask, nums)) = heap.pop() {
        if mask == target {
            return dist;
        }
        if costs.get(&mask).is_some_and(|&v| v < dist) {
            continue;
        }
        for (&pref, c) in pre.iter().zip(cost.iter()) {
            let mut temp = nums.clone();
            let ndist = dist + c;
            temp[..pref as usize].reverse();
            let nmask = encode(&temp);
            if costs.get(&nmask).is_none_or(|&v| v > ndist) {
                costs.insert(nmask, ndist);
                heap.push((Reverse(ndist), nmask, temp));
            }
        }
    }
    -1
}

fn encode(nums: &[i32]) -> u64 {
    nums.iter().fold(0, |acc, &i| (acc << 4) | i as u64)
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
