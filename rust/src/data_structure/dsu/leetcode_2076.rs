struct Solution;

pub struct DSU {
    parent: Vec<usize>,
    size: Vec<usize>,
    componets: usize,
}

impl DSU {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
            componets: n,
        }
    }

    pub fn find(&mut self, mut x: usize) -> usize {
        let mut root = x;
        while self.parent[root] != root {
            root = self.parent[root];
        }

        while self.parent[x] != root {
            let next = self.parent[x];
            self.parent[x] = root;
            x = next;
        }

        root
    }

    pub fn union(&mut self, x: usize, y: usize) -> bool {
        let (mut rx, mut ry) = (self.find(x), self.find(y));
        if rx == ry { return false; }

        if self.size[rx] < self.size[ry] {
            std::mem::swap(&mut rx, &mut ry);
        }
        self.parent[ry] = rx;
        self.size[rx] += self.size[ry];
        self.componets -= 1;
        true
    }

    pub fn is_connected(&mut self, x: usize, y: usize) -> bool {
        self.find(x) == self.find(y)
    }

    pub fn size_of(&mut self, x: usize) -> usize {
        let root = self.find(x);
        self.size[root]
    }
}


impl Solution {
    pub fn friend_requests(n: i32, restrictions: Vec<Vec<i32>>, requests: Vec<Vec<i32>>) -> Vec<bool> {
        let n = n as usize;
        let mut dsu = DSU::new(n);

        let mut ans = vec![false; requests.len()];
        for (i, p) in requests.iter().enumerate() {
            let ru = dsu.find(p[0] as usize);
            let rv = dsu.find(p[1] as usize);

            // 暴力检查 u-v 这条边加入后是否违反了限制
            let mut ok = true;
            for q in restrictions.iter() {
                // x 和 y 不能在一个连通块中
                let rx = dsu.find(q[0] as usize);
                let ry = dsu.find(q[1] as usize);
                if rx == ru && ry == rv || rx == rv && ry == ru {
                    ok = false;
                    break;
                }
            }

            if ok {
                dsu.union(p[0] as usize, p[1] as usize);
                ans[i] = true;
            }
        }

        ans
    }
}