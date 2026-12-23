mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn appeal_sum(s: String) -> i64 {
    let mut prev = [-1; 26];
    let mut res = 0;
    let mut val = 0;
    for (i, b) in s.bytes().enumerate() {
        let bi = usize::from(b - b'a');
        val += i as i64 - prev[bi];
        res += val;
        prev[bi] = i as i64;
    }
    res
}

pub fn f(s: String) -> i64 {
    let n = s.len();
    let mut prev = [-1; 26];
    let mut res = 0;
    for (i, b) in s.bytes().enumerate() {
        let bi = usize::from(b - b'a');
        res += (i as i64 - prev[bi]) * (n - i) as i64;
        prev[bi] = i as i64;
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
