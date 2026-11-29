use std::collections::HashMap;

struct Cashier {
    n: i32,
    discount: i32,
    price_map: HashMap<i32, i32>,
    curr: i32,
}


impl Cashier {
    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let mut price_map = HashMap::new();
        for (&p, &price) in products.iter().zip(prices.iter()) {
            price_map.insert(p, price);
        }

        Self {
            n,
            discount,
            price_map,
            curr: 0,
        }
    }
    
    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        let mut ans = 0.0;

        for (&p, &a) in product.iter()
            .zip(amount.iter()) {
            ans += *self.price_map.get(&p).unwrap() as f64 * a as f64;
        }
        if self.curr == self.n - 1 {
            ans -= self.discount as f64 * ans / 100.0;
        }

        self.curr = (self.curr + 1) % self.n;
        ans
    }
}
