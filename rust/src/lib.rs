mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn maximum_power_value(n: i32) -> i32 {
    let mut left = 1;
    let mut right = n;
    while left < right {
        let mid = left + (right - left) / 2;
        if f(mid, n) < f(1 + mid, n) {
            left = 1 + mid
        } else {
            right = mid
        }
    }
    mod_pow(left.into(), (n - left).into()) as i32
}

fn f(mid: i32, n: i32) -> f64 {
    f64::from(mid).log10() * f64::from(n - mid)
}

const M: i64 = 1_000_000_007;
const fn mod_pow(b: i64, exp: i64) -> i64 {
    if exp == 0 {
        return 1;
    }
    if exp & 1 == 0 {
        mod_pow(b * b % M, exp >> 1)
    } else {
        mod_pow(b * b % M, exp >> 1) * b % M
    }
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
    fn test() {
        assert_eq!(maximum_power_value(40), 339874290);
        assert_eq!(maximum_power_value(48), 470126940);
        assert_eq!(maximum_power_value(29), 953271190);
    }
}
