mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn scores_sum(nums: Vec<i32>) -> i32 {
    nums.iter()
        .map(|&num| {
            let mut x = num;
            let mut freq = [0; 10];
            while x > 0 {
                let d = x % 10;
                x /= 10;
                freq[d as usize] += 1
            }
            freq.iter()
                .enumerate()
                .filter_map(|(i, &f)| if f > 1 { Some(i as i32 * f) } else { None })
                .sum::<i32>()
        })
        .sum()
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
