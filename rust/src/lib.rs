mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn sort_items(n: i32, m: i32, mut group: Vec<i32>, before_items: Vec<Vec<i32>>) -> Vec<i32> {
    let [n, m] = [n, m].map(|v| v as usize);
    let mut adj = vec![vec![]; n];
    let mut indegs = vec![0; n];
    for (i, before) in before_items.iter().enumerate() {
        indegs[i] += before.len();
        for &v in before {
            adj[v as usize].push(i);
        }
    }
    let nodes = topo(&adj, &mut indegs);
    if nodes.len() < n {
        return vec![];
    }
    let mut group_nodes = vec![vec![]; m];
    for node in nodes {
        let g = group[node];
        if g >= 0 {
            group_nodes[g as usize].push(node);
        } else {
            // no group, but could have before relationship
            // put in singleton group
            group[node] = group_nodes.len() as i32;
            group_nodes.push(vec![node]);
        }
    }
    let mm = group_nodes.len();
    let mut gadj = vec![vec![]; mm];
    let mut gindegs = vec![0; mm];
    for node in 0..n {
        let to = group[node] as usize;
        for &before in &before_items[node] {
            let from = group[before as usize] as usize;
            if from != to {
                gindegs[to] += 1;
                gadj[from].push(to);
            }
        }
    }
    let sorted_groups = topo(&gadj, &mut gindegs);
    if sorted_groups.len() < mm {
        vec![]
    } else {
        sorted_groups
            .into_iter()
            .flat_map(|g| group_nodes[g].iter().copied())
            .map(|v| v as i32)
            .collect()
    }
}

fn topo(adj: &[Vec<usize>], indegs: &mut [usize]) -> Vec<usize> {
    use std::collections::VecDeque;

    let n = adj.len();
    let mut res = Vec::with_capacity(n);
    let mut queue: VecDeque<_> = indegs
        .iter()
        .enumerate()
        .filter_map(|(i, &d)| if d == 0 { Some(i) } else { None })
        .collect();
    while let Some(node) = queue.pop_front() {
        res.push(node);
        for &next in &adj[node] {
            indegs[next] -= 1;
            if indegs[next] == 0 {
                queue.push_back(next);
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
