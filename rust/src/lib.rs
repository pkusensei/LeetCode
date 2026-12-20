mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn extremum_ratio_sum(nums: Vec<i32>) -> i64 {
    let n = nums.len();
    let mut st = vec![];
    let mut prev_smaller = vec![-1; n];
    let mut next_smaller = vec![n as i64; n];
    let mut max = 0;
    for (idx, &num) in nums.iter().enumerate() {
        while let Some(&top) = st.last()
            && nums[top] > num
        {
            st.pop();
            next_smaller[top] = idx as i64;
        }
        if let Some(&top) = st.last() {
            prev_smaller[idx] = top as i64;
        }
        st.push(idx);
        max = max.max(num);
    }
    let tree = SegTree::new(&nums);
    let mut res = 0;
    for (idx, &num) in nums.iter().enumerate() {
        let total = (idx as i64 - prev_smaller[idx]) * (next_smaller[idx] - idx as i64);
        res += total;
        for val in (2 * num..=max).step_by(num as usize) {
            let left = prev_smaller[idx].max(tree.find_left(idx, val));
            let right = next_smaller[idx].min(tree.find_right(idx, val));
            let below = (idx as i64 - left) * (right - idx as i64);
            if below == total {
                break;
            }
            res += total - below;
        }
    }
    res
}

struct SegTree {
    tree: Vec<i32>,
    n: usize,
}

impl SegTree {
    fn new(nums: &[i32]) -> Self {
        let n = nums.len();
        let mut s = Self {
            tree: vec![0; 4 * n],
            n,
        };
        s.build(nums, 1, 0, n - 1);
        s
    }

    fn build(&mut self, nums: &[i32], node: usize, left: usize, right: usize) {
        if left == right {
            self.tree[node] = nums[left];
            return;
        }
        let mid = left.midpoint(right);
        self.build(nums, 2 * node, left, mid);
        self.build(nums, 1 + 2 * node, 1 + mid, right);
        self.tree[node] = self.tree[2 * node].max(self.tree[1 + 2 * node]);
    }

    fn find_left(&self, idx: usize, val: i32) -> i64 {
        self.nearest(1, 0, self.n - 1, idx, val, true)
    }

    fn find_right(&self, idx: usize, val: i32) -> i64 {
        self.nearest(1, 0, self.n - 1, idx, val, false)
    }

    fn nearest(
        &self,
        node: usize,
        left: usize,
        right: usize,
        idx: usize,
        val: i32,
        dir: bool,
    ) -> i64 {
        let missing = if dir { -1 } else { self.n as i64 };
        // too small or out_of_range
        if self.tree[node] < val || if dir { idx <= left } else { right <= idx } {
            return missing;
        }
        if left == right {
            return left as i64;
        }
        let mid = left.midpoint(right);
        if dir {
            let v = self.nearest(1 + 2 * node, 1 + mid, right, idx, val, true);
            if v != -1 {
                return v;
            }
            self.nearest(2 * node, left, mid, idx, val, true)
        } else {
            let v = self.nearest(2 * node, left, mid, idx, val, false);
            if v != self.n as i64 {
                return v;
            }
            self.nearest(1 + 2 * node, 1 + mid, right, idx, val, false)
        }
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
    fn basics() {
        assert_eq!(extremum_ratio_sum(vec![2, 1]), 4);
    }

    #[test]
    fn test() {}
}
