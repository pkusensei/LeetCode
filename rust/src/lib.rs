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
    let mut prefix = vec![[0, 0]; n];
    for i in 0..n {
        prefix[i][1] = i64::from(revenue[i]);
    }
    let mut suffix = prefix.clone();
    let mut res = 0;
    for idx in 0..n {
        if idx > 0 {
            prefix[idx][0] = prefix[idx][0]
                .max(prefix[idx - 1][0])
                .max(prefix[idx - 1][1]);
        }
        let left = positions.partition_point(|&v| v <= positions[idx] - gap);
        if left > 0 {
            prefix[idx][1] = prefix[idx][1]
                .max(prefix[left - 1][0].max(prefix[left - 1][1]) + i64::from(revenue[idx]));
        }
    }
    for idx in (0..n).rev() {
        if idx < n - 1 {
            suffix[idx][0] = suffix[idx][0]
                .max(suffix[1 + idx][0])
                .max(suffix[1 + idx][1]);
        }
        let right = positions.partition_point(|&v| v < positions[idx] + gap);
        if right < n {
            suffix[idx][1] = suffix[idx][1]
                .max(suffix[right][0].max(suffix[right][1]) + i64::from(revenue[idx]));
        }
    }
    res = res.max(prefix[n - 1][0]).max(prefix[n - 1][1]);
    for idx in 0..n {
        let curr = i64::from(boost) * i64::from(revenue[idx]);
        res = res.max(curr);
        let right = positions.partition_point(|&v| v < positions[idx] + 2 * gap);
        let left = positions.partition_point(|&v| v <= positions[idx] - 2 * gap);
        if idx == 0 {
            let v = suffix.get(right).unwrap_or(&[0, 0]);
            res = res.max(curr + v[0].max(v[1]));
        } else if idx == n - 1 {
            if left > 0 {
                let v = prefix[left - 1];
                res = res.max(curr + v[0].max(v[1]));
            }
        } else {
            let a = suffix.get(right).unwrap_or(&[0, 0]);
            let b = if left > 0 { prefix[left - 1] } else { [0, 0] };
            res = res.max(curr + a[0].max(a[1]) + b[0].max(b[1]));
        }
    }
    res
}

fn dfs(
    positions: &[i32],
    revenue: &[i32],
    gap: i32,
    boost: i32,
    idx: usize,
    memo: &mut [[i64; 2]],
) -> i64 {
    if idx >= positions.len() {
        return 0;
    }
    let used = usize::from(boost == 0);
    if memo[idx][used] > -1 {
        return memo[idx][used];
    }
    let skip = dfs(positions, revenue, gap, boost, 1 + idx, memo);
    let i = positions.partition_point(|&v| v < positions[idx] + gap);
    let mut take = i64::from(revenue[idx]) + dfs(positions, revenue, gap, boost, i, memo);
    if boost > 0 {
        let i = positions.partition_point(|&v| v < positions[idx] + 2 * gap);
        let v =
            i64::from(revenue[idx]) * i64::from(boost) + dfs(positions, revenue, gap, 0, i, memo);
        take = take.max(v);
    }
    let res = take.max(skip);
    memo[idx][used] = res;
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
