mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn find_farmland(mut land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let [rows, cols] = get_dimensions(&land);
    let mut res = vec![];
    for r in 0..rows {
        for c in 0..cols {
            if land[r][c] == 1 {
                let mut rr = r;
                let mut cc = c;
                while rr < rows && land[rr][c] == 1 {
                    cc = c;
                    while cc < cols && land[rr][cc] == 1 {
                        land[rr][cc] = 0;
                        cc += 1;
                    }
                    rr += 1;
                }
                res.push(vec![r as i32, c as i32, rr as i32 - 1, cc as i32 - 1]);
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
