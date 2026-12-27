mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn count_subarrays(nums: Vec<i32>, queries: Vec<Vec<i32>>) -> Vec<i64> {
    let n = nums.len();
    let mut all_states = Vec::with_capacity(n);
    let mut running: Vec<State> = vec![];
    for (idx, &num) in nums.iter().enumerate() {
        let mut merged_states: Vec<State> = Vec::with_capacity(64);
        let mut new_states = Vec::with_capacity(64);
        new_states.push(State {
            and: num,
            gcd: num,
            left: idx,
            right: idx,
        });
        for &prev in running.iter() {
            let and = prev.and & num;
            let gcd_ = gcd(prev.gcd, num);
            new_states.push(State {
                and,
                gcd: gcd_,
                ..prev
            });
        }
        for &curr in new_states.iter() {
            if let Some(prev) = merged_states.last_mut()
                && (prev.and == curr.and && prev.gcd == curr.gcd)
            {
                prev.left = curr.left;
            } else {
                merged_states.push(curr);
            }
        }
        all_states.push(merged_states.clone());
        running = merged_states;
    }
    let mut buckets = vec![vec![]; n];
    for (qi, q) in queries.iter().enumerate() {
        buckets[q[1] as usize].push((q[0], qi));
    }
    let mut st = SegTree::new(n);
    let mut res = vec![0; queries.len()];
    for idx in 0..n {
        for &state in all_states[idx].iter() {
            if state.and == state.gcd {
                st.update(state.left, state.right, 1);
            }
        }
        for &(left, qi) in buckets[idx].iter() {
            res[qi] = st.query(left as usize, idx);
        }
    }
    res
}

const fn gcd(mut a: i32, mut b: i32) -> i32 {
    while a != 0 {
        [a, b] = [b % a, a];
    }
    b
}

#[derive(Clone, Copy)]
struct State {
    and: i32,
    gcd: i32,
    left: usize,
    right: usize,
}

struct SegTree {
    sum: Vec<i64>,
    lazy: Vec<i64>,
    n: usize,
}

impl SegTree {
    fn new(n: usize) -> Self {
        Self {
            sum: vec![0; 4 * n],
            lazy: vec![0; 4 * n],
            n,
        }
    }

    fn update(&mut self, ql: usize, qr: usize, val: i64) {
        self._update(1, 0, self.n - 1, ql, qr, val);
    }

    fn _update(&mut self, node: usize, left: usize, right: usize, ql: usize, qr: usize, val: i64) {
        self.push(node, left, right);
        if qr < left || right < ql {
            return;
        }
        if ql <= left && right <= qr {
            self.lazy[node] += val;
            self.push(node, left, right);
            return;
        }
        let mid = left.midpoint(right);
        self._update(2 * node, left, mid, ql, qr, val);
        self._update(1 + 2 * node, 1 + mid, right, ql, qr, val);
        self.sum[node] = self.sum[2 * node] + self.sum[1 + 2 * node];
    }

    fn query(&mut self, ql: usize, qr: usize) -> i64 {
        self._query(1, 0, self.n - 1, ql, qr)
    }

    fn _query(&mut self, node: usize, left: usize, right: usize, ql: usize, qr: usize) -> i64 {
        self.push(node, left, right);
        if qr < left || right < ql {
            return 0;
        }
        if ql <= left && right <= qr {
            return self.sum[node];
        }
        let mid = left.midpoint(right);
        self._query(2 * node, left, mid, ql, qr) + self._query(1 + 2 * node, 1 + mid, right, ql, qr)
    }

    fn push(&mut self, node: usize, left: usize, right: usize) {
        if self.lazy[node] == 0 {
            return;
        }
        self.sum[node] += (1 + right - left) as i64 * self.lazy[node];
        if left < right {
            self.lazy[2 * node] += self.lazy[node];
            self.lazy[1 + 2 * node] += self.lazy[node];
        }
        self.lazy[node] = 0;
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
