mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
    use std::collections::HashMap;
    let mut s = s.into_bytes();
    let n = s.len();
    let mut dsu = DSU::new(n);
    for p in pairs.iter() {
        let [x, y] = p[..] else { unreachable!() };
        dsu.union(x as usize, y as usize);
    }
    let mut groups = HashMap::new();
    for (i, &b) in s.iter().enumerate() {
        let root = dsu.find(i);
        let v = groups.entry(root).or_insert((vec![], [0; 26]));
        v.0.push(i);
        v.1[usize::from(b - b'a')] += 1;
    }
    for (ids, mut freq) in groups.into_values() {
        let mut i = 0;
        for idx in ids {
            while freq[i] == 0 {
                i += 1;
            }
            s[idx] = i as u8 + b'a';
            freq[i] -= 1;
        }
    }
    String::from_utf8(s).unwrap()
}

struct DSU {
    parent: Vec<usize>,
    rank: Vec<i32>,
}

impl DSU {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            rank: vec![0; n],
        }
    }

    fn find(&mut self, v: usize) -> usize {
        if self.parent[v] != v {
            self.parent[v] = self.find(self.parent[v])
        }
        self.parent[v]
    }

    fn union(&mut self, x: usize, y: usize) {
        let [rx, ry] = [x, y].map(|v| self.find(v));
        if rx == ry {
            return;
        }
        match self.rank[rx].cmp(&self.rank[ry]) {
            std::cmp::Ordering::Less => self.parent[rx] = ry,
            std::cmp::Ordering::Equal => {
                self.parent[ry] = rx;
                self.rank[rx] += 1;
            }
            std::cmp::Ordering::Greater => self.parent[ry] = rx,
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
    fn basics() {}

    #[test]
    fn test() {}
}
