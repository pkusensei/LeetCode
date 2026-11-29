mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn max_revenue(positions: Vec<i32>, revenue: Vec<i32>, gap: i32, boost: i32) -> i64 {
    let n = positions.len();
    let mut prefix = vec![0; n];
    for idx in 0..n {
        if idx > 0 {
            prefix[idx] = prefix[idx - 1];
        }
        let left = positions.partition_point(|&v| v <= positions[idx] - gap);
        let curr = i64::from(revenue[idx]) + if left > 0 { prefix[left - 1] } else { 0 };
        prefix[idx] = prefix[idx].max(curr);
    }
    let mut res = prefix[n - 1];
    let mut suffix = vec![0; n];
    for idx in (0..n).rev() {
        if idx < n - 1 {
            suffix[idx] = suffix[1 + idx];
        }
        let right = positions.partition_point(|&v| v < positions[idx] + gap);
        let curr = i64::from(revenue[idx]) + suffix.get(right).unwrap_or(&0);
        suffix[idx] = suffix[idx].max(curr);
    }
    for idx in 0..n {
        let curr = i64::from(boost) * i64::from(revenue[idx]);
        res = res.max(curr);
        let right = positions.partition_point(|&v| v < positions[idx] + 2 * gap);
        let left = positions.partition_point(|&v| v <= positions[idx] - 2 * gap);
        let temp =
            curr + suffix.get(right).unwrap_or(&0) + if left > 0 { prefix[left - 1] } else { 0 };
        res = res.max(temp);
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
