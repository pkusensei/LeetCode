mod binary_lifting;
mod dsu;
mod fenwick_tree;
mod helper;
mod matrix;
mod seg_tree;
mod trie;

#[allow(unused_imports)]
use helper::*;

struct Cashier {
    prices: [f64; 201],
    discount: f64,
    n: i32,
    count: i32,
}

impl Cashier {
    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let mut p = [0.0; 201];
        for (&pro, &pri) in products.iter().zip(&prices) {
            p[pro as usize] = f64::from(pri);
        }
        Self {
            prices: p,
            discount: (100.0 - f64::from(discount)) / 100.0,
            n,
            count: 0,
        }
    }

    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        let mut p = 0.0;
        for (&pro, &a) in product.iter().zip(&amount) {
            p += self.prices[pro as usize] * f64::from(a);
        }
        self.count += 1;
        if self.count == self.n {
            self.count = 0;
            p * self.discount
        } else {
            p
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
