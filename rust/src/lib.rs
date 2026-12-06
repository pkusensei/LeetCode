mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn min_steps_to_target(grid: Vec<Vec<i32>>, target: Vec<i32>) -> i32 {
    use std::collections::VecDeque;
    const D: [[i32; 2]; 4] = [[-1, 0], [0, 1], [1, 0], [0, -1]];

    let [rows, cols] = get_dimensions(&grid);
    let [tr, tc] = [0, 1].map(|i| target[i] as usize);
    let mut queue = VecDeque::from([(tr, tc, 1)]);
    let mut seen = vec![vec![false; cols]; rows];
    seen[tr][tc] = true;
    while let Some((r, c, step)) = queue.pop_front() {
        if check(&grid, r, c) {
            return step;
        }
        let v = grid[r][c];
        for bit in 0..4 {
            if v & (1 << bit) > 0 {
                let nr = r as i32 + D[bit][0];
                let nc = c as i32 + D[bit][1];
                if 0 <= nr
                    && nr < rows as i32
                    && 0 <= nc
                    && nc < cols as i32
                    && !seen[nr as usize][nc as usize]
                {
                    seen[nr as usize][nc as usize] = true;
                    queue.push_back((nr as usize, nc as usize, 1 + step));
                }
            }
        }
    }
    -1
}

fn check(grid: &[Vec<i32>], r: usize, c: usize) -> bool {
    let [rows, cols] = get_dimensions(&grid);
    let v = grid[r][c];
    (r == 0 && v & (1 << 0) > 0)
        || (r == rows - 1 && v & (1 << 2) > 0)
        || (c == 0 && v & (1 << 3) > 0)
        || (c == cols - 1 && v & (1 << 1) > 0)
}

// 0 1 up
// 1 2 right
// 2 4 down
// 3 8 left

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
        let grid: Vec<Vec<i32>> = vec![vec![3, 12, 0], vec![0, 3, 8]];
        let target: Vec<i32> = vec![1, 2];
        assert_eq!(min_steps_to_target(grid, target), 4);

        let grid: Vec<Vec<i32>> = vec![vec![6, 12], vec![3, 9]];
        let target: Vec<i32> = vec![1, 1];
        assert_eq!(min_steps_to_target(grid, target), -1);

        let grid: Vec<Vec<i32>> = vec![vec![1]];
        let target: Vec<i32> = vec![0, 0];
        assert_eq!(min_steps_to_target(grid, target), 1);
    }

    #[test]
    fn test() {}
}
