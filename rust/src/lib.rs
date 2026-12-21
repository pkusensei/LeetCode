mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

use std::collections::HashMap;

#[allow(unused_imports)]
use helper::*;

pub fn possibly_equals(s1: String, s2: String) -> bool {
    let s1 = s1.as_bytes();
    let s2 = s2.as_bytes();
    dfs(s1, s2, 0, 0, 0, &mut HashMap::new())
}

fn dfs(
    s1: &[u8],
    s2: &[u8],
    i1: usize,
    i2: usize,
    diff: i32,
    memo: &mut HashMap<(usize, usize, i32), bool>,
) -> bool {
    if i1 >= s1.len() && i2 >= s2.len() {
        return diff == 0;
    }
    let key = (i1, i2, diff);
    if let Some(&v) = memo.get(&key) {
        return v;
    }
    if let (Some(b1), Some(b2)) = (s1.get(i1), s2.get(i2))
        && b1 == b2
        && diff == 0
        && dfs(s1, s2, 1 + i1, 1 + i2, 0, memo)
    {
        memo.insert(key, true);
        return true;
    }
    if let Some(b) = s1.get(i1)
        && b.is_ascii_alphabetic()
        && diff > 0
        && dfs(s1, s2, 1 + i1, i2, diff - 1, memo)
    {
        memo.insert(key, true);
        return true;
    }
    if let Some(b) = s2.get(i2)
        && b.is_ascii_alphabetic()
        && diff < 0
        && dfs(s1, s2, i1, 1 + i2, 1 + diff, memo)
    {
        memo.insert(key, true);
        return true;
    }
    let mut val = 0;
    let mut idx = i1;
    while let Some(&b) = s1.get(idx)
        && b.is_ascii_digit()
    {
        val = val * 10 + i32::from(b - b'0');
        if dfs(s1, s2, 1 + idx, i2, diff - val, memo) {
            memo.insert(key, true);
            return true;
        }
        idx += 1;
    }
    val = 0;
    idx = i2;
    while let Some(&b) = s2.get(idx)
        && b.is_ascii_digit()
    {
        val = 10 * val + i32::from(b - b'0');
        if dfs(s1, s2, i1, 1 + idx, val + diff, memo) {
            memo.insert(key, true);
            return true;
        }
        idx += 1;
    }
    memo.insert(key, false);
    false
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
