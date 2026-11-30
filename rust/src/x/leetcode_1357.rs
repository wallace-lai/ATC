// 法一：哈希表
// 存在的问题：
// 1. 哈希表每次查询都需要做哈希、比较、Option解包
// 2. 浮点累加每次都是 f64 乘法，有误差也有开销

#[cfg(any())]
use std::collections::HashMap;

#[cfg(any())]
struct Cashier {
    n: i32,
    discount: i32,
    price_map: HashMap<i32, i32>,
    curr: i32,
}

#[cfg(any())]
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

// 法二：法一性能优化版本

struct Cashier {
    n: usize,
    discount: i32,
    price_table: [i32; 201],    // 商品编号 1..=200 直接映射为价格
    curr: usize,    // 已经接待的顾客数（不包括本次）
}

impl Cashier {

    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let mut table = [0; 201];
        for (&p, &price) in products.iter().zip(prices.iter()) {
            table[p as usize] = price;
        }

        Self {
            n: n as usize,
            discount,
            price_table: table,
            curr: 0
        }
    }
    
    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        // 整数累加，避免浮点误差与逐次浮点运算
        let mut total: i64 = 0;
        for (&p, &a) in product.iter().zip(amount.iter()) {
            total += self.price_table[p as usize] as i64 * a as i64;
        }

        // 更新计数，判断是否是第 n 个顾客
        self.curr += 1;
        let apply_discount = self.curr == self.n;
        if apply_discount {
            self.curr = 0;
        }

        if apply_discount {
            total as f64 * (100 - self.discount) as f64 / 100.0
        } else {
            total as _
        }
    }
}
