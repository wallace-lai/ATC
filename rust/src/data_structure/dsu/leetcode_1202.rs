struct Solution;

pub struct DSU {
    parent: Vec<usize>,
    size: Vec<usize>,   // 根节点存分量大小
    components: usize,  // 当前连通分量个数
}

impl DSU {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
            components: n
        }
    }

    // 迭代路径压缩，避免递归，完整路径压缩
    pub fn find(&mut self, mut x: usize) -> usize {
        let mut root = x;
        while self.parent[root] != root {
            root = self.parent[root];
        }

        // 路径压缩：把路径上的点直接挂到根节点
        while self.parent[x] != root {
            let next = self.parent[x];
            self.parent[x] = root;
            x = next;
        }

        root
    }

    // 返回 true 表示本次合并真的合并了两个不同的集合
    pub fn union(&mut self, x: usize, y: usize) -> bool {
        let (mut rx, mut ry) = (self.find(x), self.find(y));
        if rx == ry { return false; }

        if self.size[rx] < self.size[ry] {
            std::mem::swap(&mut rx, &mut ry);
        }
        self.parent[ry] = rx;
        self.size[rx] += self.size[ry];
        self.components -= 1;
        true
    }

    // 判断 x 和 y 是否相连（位于同一个连通分量中）
    pub fn connected(&mut self, x: usize, y: usize) -> bool {
        self.find(x) == self.find(y)
    }

    // 返回 x 所在集合的元素个数
    pub fn size_of(&mut self, x: usize) -> usize {
        let root = self.find(x);
        self.size[root]
    }
}

impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        let n = s.len();
        let mut dsu = DSU::new(n);

        for p in pairs.iter() {
            let x = p[0] as usize;
            let y = p[1] as usize;
            dsu.union(x, y);
        }

        // 将同一个连通块中的下标分到同一组
        let mut groups = vec![vec![]; n];
        for i in 0..n {
            groups[dsu.find(i)].push(i);
        }

        let b = s.as_bytes();
        let mut v = vec![0u8; n];
        let mut t = Vec::with_capacity(n);
        for g in groups.iter() {
            t.clear();
            for &i in g {
                t.push(b[i]);
            }
            t.sort_unstable();

            for i in 0..t.len() {
                v[g[i]] = t[i];
            }
        }

        unsafe { String::from_utf8_unchecked(v) }
    }
}