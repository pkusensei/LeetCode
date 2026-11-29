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

pub fn with_seg_tree(mut nums: Vec<i32>, queries: Vec<Vec<i32>>) -> Vec<i64> {
    let mut st = SegTree::new(&nums);
    let mut res = vec![];
    for q in queries.iter() {
        if q[0] == 1 {
            let [idx, val] = q[1..] else { unreachable!() };
            let idx = idx as usize;
            let delta = i64::from(val - nums[idx]);
            nums[idx] = val;
            st.update(idx, delta);
        } else {
            let [left, right] = q[1..] else {
                unreachable!()
            };
            let [ql, qr] = [left, right].map(|v| v as usize);
            res.push(st.query(ql, qr));
        }
    }
    res
}

struct SegTree {
    sum: Vec<i64>,
    isum: Vec<i64>,
    n: usize,
}

impl SegTree {
    fn new(nums: &[i32]) -> Self {
        let n = nums.len();
        let mut s = SegTree {
            sum: vec![0; 4 * n],
            isum: vec![0; 4 * n],
            n,
        };
        s.build(1, 0, n - 1, nums);
        s
    }

    fn build(&mut self, node: usize, left: usize, right: usize, nums: &[i32]) {
        if left == right {
            self.sum[node] = i64::from(nums[left]);
            self.isum[node] = i64::from(nums[left]) * (1 + left as i64);
            return;
        }
        let mid = left.midpoint(right);
        self.build(2 * node, left, mid, nums);
        self.build(1 + 2 * node, 1 + mid, right, nums);
        self.merge(node);
    }

    fn merge(&mut self, node: usize) {
        self.sum[node] = self.sum[2 * node] + self.sum[1 + 2 * node];
        self.isum[node] = self.isum[2 * node] + self.isum[1 + 2 * node];
    }

    fn update(&mut self, idx: usize, val: i64) {
        self._update(1, 0, self.n - 1, idx, val);
    }

    fn _update(&mut self, node: usize, left: usize, right: usize, idx: usize, val: i64) {
        if left == right {
            self.sum[node] += val;
            self.isum[node] += (1 + left as i64) * val;
            return;
        }
        let mid = left.midpoint(right);
        if idx <= mid {
            self._update(2 * node, left, mid, idx, val);
        } else {
            self._update(1 + 2 * node, 1 + mid, right, idx, val);
        }
        self.merge(node);
    }

    fn query(&self, ql: usize, qr: usize) -> i64 {
        let [sum, isum] = self._query(1, 0, self.n - 1, ql, qr);
        isum - ql as i64 * sum
    }

    fn _query(&self, node: usize, left: usize, right: usize, ql: usize, qr: usize) -> [i64; 2] {
        if qr < left || right < ql {
            return [0, 0];
        }
        if ql <= left && right <= qr {
            return [self.sum[node], self.isum[node]];
        }
        let mid = left.midpoint(right);
        let a = self._query(2 * node, left, mid, ql, qr);
        let b = self._query(1 + 2 * node, 1 + mid, right, ql, qr);
        [a[0] + b[0], a[1] + b[1]]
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
