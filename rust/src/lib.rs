mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn count_pyramids(grid: Vec<Vec<i32>>) -> i32 {
    let [rows, cols] = get_dimensions(&grid);
    let mut res = 0;
    let mut dp = grid.clone();
    for r in (0..rows - 1).rev() {
        for c in 1..cols - 1 {
            if dp[1 + r][c] > 0 && dp[r][c] > 0 {
                let v = 1 + dp[1 + r][c - 1].min(dp[1 + r][1 + c]);
                res += v - 1;
                dp[r][c] = v;
            }
        }
    }
    dp = grid.clone();
    for r in 1..rows {
        for c in 1..cols - 1 {
            if dp[r][c] > 0 && dp[r - 1][c] > 0 {
                let v = 1 + dp[r - 1][c - 1].min(dp[r - 1][1 + c]);
                res += v - 1;
                dp[r][c] = v;
            }
        }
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
