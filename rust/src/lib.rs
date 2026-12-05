mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn candy_distribution(mut num_adults: i32, mut num_children: i32) -> i32 {
    let [mut a, mut b] = [4, 8];
    num_children += 1;
    let both = (num_adults / a).min(num_children / b);
    num_adults -= a * both;
    num_children -= b * both;
    let mut turn = both;
    if num_children <= b {
        if num_children > 0 {
            turn += 1;
        }
    } else {
        b += a - num_adults;
        num_children -= b;
        turn += 1;
        b = 12;
        if num_children > 0 {
            turn += num_children / b + if num_children % b > 0 { 1 } else { 0 };
        }
    }
    5 * (turn - 1)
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
        assert_eq!(candy_distribution(3, 20), 5);
        assert_eq!(candy_distribution(0, 7), 0);
    }
}
