mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn count_subarrays(nums: Vec<i32>) -> i64 {
    let n = nums.len();
    let st = SegTree::new(&nums);
    let mut res = 0;
    for (idx, &num) in nums.iter().enumerate() {
        let mut val = Node::new(num);
        let mut right = idx;
        while right < n {
            let v = st.query(1 + right, val);
            if val.and == val.gcd {
                res += (v - right) as i64
            }
            if v == n {
                break;
            }
            val = val.merge(Node::new(nums[v]));
            right = v;
        }
    }
    res
}

const fn gcd(a: i32, b: i32) -> i32 {
    if a == 0 { b } else { gcd(b % a, a) }
}

struct SegTree {
    tree: Vec<Node>,
    n: usize,
}

impl SegTree {
    fn new(nums: &[i32]) -> Self {
        let n = nums.len();
        let mut s = Self {
            tree: vec![Node::default(); 4 * n],
            n,
        };
        s.build(nums, 1, 0, n - 1);
        s
    }

    fn build(&mut self, nums: &[i32], node: usize, left: usize, right: usize) {
        if left == right {
            self.tree[node] = Node::new(nums[left]);
            return;
        }
        let mid = left.midpoint(right);
        self.build(nums, 2 * node, left, mid);
        self.build(nums, 1 + 2 * node, 1 + mid, right);
        self.tree[node] = self.tree[2 * node].merge(self.tree[1 + 2 * node]);
    }

    fn query(&self, idx: usize, val: Node) -> usize {
        // unqrap_or(idx) vs unqrap_or(n)
        self._query(1, 0, self.n - 1, idx, val).unwrap_or(self.n)
    }

    fn _query(
        &self,
        node: usize,
        left: usize,
        right: usize,
        idx: usize,
        val: Node,
    ) -> Option<usize> {
        if right < idx {
            return None;
        }
        if idx <= left && self.tree[node].merge(val) == val {
            return None;
        }
        if left == right {
            return Some(left);
        }
        let mid = left.midpoint(right);
        let a = self._query(2 * node, left, mid, idx, val);
        // let b = self._query(1 + 2 * node, 1 + mid, right, idx, val);
        a.or_else(|| self._query(1 + 2 * node, 1 + mid, right, idx, val))
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Node {
    and: i32,
    gcd: i32,
}

impl Node {
    const fn new(num: i32) -> Self {
        Self { and: num, gcd: num }
    }

    const fn merge(self, other: Self) -> Self {
        Self {
            and: self.and & other.and,
            gcd: gcd(self.gcd, other.gcd),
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
        assert_eq!(count_subarrays(vec![1, 3, 7]), 5);
    }

    #[test]
    fn test() {
        assert_eq!(count_subarrays(vec![7, 1]), 3);
    }
}
