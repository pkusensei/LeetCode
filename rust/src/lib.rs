mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
    let n = nums.len();
    let mut inc_st = vec![];
    let mut dec_st = vec![];
    let mut res = 0;
    for (idx, &num) in nums.iter().enumerate() {
        while let Some(&top) = inc_st.last()
            && nums[top] >= num
        {
            inc_st.pop();
            let left = inc_st.last().map(|&v| v as i64).unwrap_or(-1);
            res -= i64::from(nums[top]) * (idx - top) as i64 * (top as i64 - left);
        }
        inc_st.push(idx);

        while let Some(&top) = dec_st.last()
            && nums[top] <= num
        {
            dec_st.pop();
            let left = dec_st.last().map(|&v| v as i64).unwrap_or(-1);
            res += i64::from(nums[top]) * (idx - top) as i64 * (top as i64 - left);
        }
        dec_st.push(idx);
    }
    while let Some(top) = inc_st.pop() {
        let left = inc_st.last().map(|&v| v as i64).unwrap_or(-1);
        res -= i64::from(nums[top]) * (n - top) as i64 * (top as i64 - left);
    }
    while let Some(top) = dec_st.pop() {
        let left = dec_st.last().map(|&v| v as i64).unwrap_or(-1);
        res += i64::from(nums[top]) * (n - top) as i64 * (top as i64 - left);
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
    fn basics() {
        let nums: Vec<i32> = vec![1, 2, 3];
        assert_eq!(sub_array_ranges(nums), 4);
    }

    #[test]
    fn test() {}
}
