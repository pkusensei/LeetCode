mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn min_lights(lights: Vec<i32>) -> i32 {
    let n = lights.len() as i32;
    let mut intervals = vec![];
    for (i, &v) in lights.iter().enumerate() {
        if v > 0 {
            let a = (i as i32 - v).max(0);
            let b = (i as i32 + v).min(n - 1);
            intervals.push([a, b]);
        }
    }
    if intervals.is_empty() {
        return (2 + n) / 3;
    }
    intervals.sort_unstable();
    let mut end = -1;
    let mut res = 0;
    for [s, e] in intervals {
        if s > end {
            res += (1 + s - end) / 3;
        }
        end = end.max(e);
    }
    res += (1 + n - end) / 3;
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
