mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn decrypt_message(s: String) -> String {
    let mut v: Vec<_> = s
        .split_ascii_whitespace()
        .flat_map(|s| {
            let (a, b) = s.split_once('#').unwrap();
            let mut a = a.as_bytes().to_vec();
            let b = 26 - b.parse::<i32>().unwrap() % 26;
            for v in a.iter_mut() {
                *v = ((*v) - b'a' + b as u8) % 26 + b'a';
            }
            a.push(b' ');
            a
        })
        .collect();
    v.pop();
    String::from_utf8(v).unwrap()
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
