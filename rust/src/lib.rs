mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn flip_lights(n: i32, presses: i32) -> i32 {
    let n = n.min(3) as usize;
    match presses {
        0 => 1,
        1 => [2, 3, 4][n - 1],
        2 => [2, 4, 7][n - 1],
        _ => [2, 4, 8][n - 1],
    }
}

pub fn f(n: i32, presses: i32) -> i32 {
    use std::collections::HashSet;

    let mut seen = HashSet::new();
    let n = n.min(6);
    let shift = 0.max(6 - n);
    for cand in 0_i32..16 {
        let b = cand.count_ones() as i32;
        if b & 1 == presses & 1 && b <= presses {
            let mut curr = 0;
            if cand & (1 << 0) > 0 {
                curr ^= 0b111_111 >> shift;
            }
            if cand & (1 << 1) > 0 {
                curr ^= 0b010_101 >> shift;
            }
            if cand & (1 << 2) > 0 {
                curr ^= 0b101_010 >> shift;
            }
            if cand & (1 << 3) > 0 {
                curr ^= 0b100_100 >> shift;
            }
            seen.insert(curr);
        }
    }
    seen.len() as i32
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
