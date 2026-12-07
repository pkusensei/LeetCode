mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn minimum_buckets(hamsters: String) -> i32 {
    let (s, n) = (hamsters.as_bytes(), hamsters.len());
    let mut last = None;
    let mut res = 0;
    for (idx, &b) in s.iter().enumerate() {
        if b == b'H' {
            if last.is_none_or(|v| 1 + v < idx) {
                last = Some(1 + idx);
                if s.get(1 + idx).is_none_or(|&v| v == b'H') {
                    if idx > 0 {
                        if s[idx - 1] == b'H' {
                            return -1;
                        } else {
                            last = Some(idx - 1)
                        }
                    } else {
                        return -1;
                    }
                }
                res += 1;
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
