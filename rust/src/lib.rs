mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn range_weighted_sum(mut nums: Vec<i32>, queries: Vec<Vec<i32>>) -> Vec<i64> {
    let n = nums.len();
    let mut ft = FenwickTree::new(n);
    let mut ift = FenwickTree::new(n);
    for (i, &num) in nums.iter().enumerate() {
        let num = i64::from(num);
        ft.update(1 + i, num);
        ift.update(1 + i, (1 + i as i64) * num);
    }
    let mut res = vec![];
    for q in &queries {
        if q[0] == 1 {
            let [idx, val] = q[1..] else { unreachable!() };
            let idx = idx as usize;
            let delta = i64::from(val - nums[idx]);
            nums[idx] = val;
            ft.update(1 + idx, delta);
            ift.update(1 + idx, (1 + idx as i64) * delta);
        } else {
            let [left, right] = q[1..] else {
                unreachable!()
            };
            let [ql, qr] = [left, right].map(|v| 1 + v as usize);
            res.push(ift.range_query(ql, qr) - i64::from(left) * ft.range_query(ql, qr));
        }
    }
    res
}

struct FenwickTree {
    tree: Vec<i64>,
    n: usize,
}

impl FenwickTree {
    fn new(n: usize) -> Self {
        Self {
            tree: vec![0; 1 + n],
            n,
        }
    }

    fn update(&mut self, mut idx: usize, val: i64) {
        while idx <= self.n {
            self.tree[idx] += val;
            idx += idx & idx.wrapping_neg();
        }
    }

    fn query(&self, mut idx: usize) -> i64 {
        let mut res = 0;
        while idx > 0 {
            res += self.tree[idx];
            idx -= idx & idx.wrapping_neg()
        }
        res
    }

    fn range_query(&self, left: usize, right: usize) -> i64 {
        self.query(right) - self.query(left - 1)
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
    fn test() {}
}
