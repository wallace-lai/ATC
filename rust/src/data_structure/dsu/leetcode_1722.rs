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


#[cfg(any())]
// 法一：并查集 + 哈希表
impl Solution {

    fn hanning_distance(a: &[i32], b: &[i32]) -> i32 {
        assert_eq!(a.len(), b.len());
        a.iter().zip(b.iter())
            .filter(|(x, y)| x != y)
            .count() as _
    }

    pub fn minimum_hamming_distance(source: Vec<i32>, target: Vec<i32>, allowed_swaps: Vec<Vec<i32>>) -> i32 {
        if allowed_swaps.is_empty() {
            return Self::hanning_distance(&source, &target);
        }

        let n = source.len();
        let mut ans = 0;
        
        let mut nochange: HashSet<usize> = (0..n).collect();
        let mut dsu = DSU::new(n);
        for p in allowed_swaps.iter() {
            let x = p[0] as usize;
            let y = p[1] as usize;
            dsu.union(x, y);
            nochange.remove(&x);
            nochange.remove(&y);
        }

        let mut a = Vec::with_capacity(n);
        let mut b = Vec::with_capacity(n);
        for i in nochange {
            a.push(source[i]);
            b.push(target[i]);
        }
        ans += Self::hanning_distance(&a, &b);

        let mut count: HashMap<i32, u32> = HashMap::with_capacity(n);
        let mut count_distance = |a: &[i32], b: &[i32]| -> i32 {
            count.clear();
            for &x in a {
                *count.entry(x).or_insert(0) += 1;
            }
            let mut total = 0;
            for x in b {
                if let Some(c) = count.get_mut(x) {
                    if *c > 0 {
                        *c -= 1;
                        total += 1;
                    }
                }
            }

            a.len() as i32 - total
        };

    
        let mut groups = vec![vec![]; n];
        for i in 0..n {
            groups[dsu.find(i)].push(i);
        }
        for g in groups.iter() {
            a.clear();
            b.clear();
            for &i in g {
                a.push(source[i]);
                b.push(target[i]);
            }
            ans += count_distance(&a, &b);
        }

        ans
    }
}

// 法二：法一的性能优化版本
use std::collections::HashMap;

impl Solution {
    pub fn minimum_hamming_distance(
        source: Vec<i32>,
        target: Vec<i32>,
        allowed_swaps: Vec<Vec<i32>>,
    ) -> i32 {
        let n = source.len();
        let mut dsu = DSU::new(n);
        for p in &allowed_swaps {
            dsu.union(p[0] as usize, p[1] as usize);
        }

        // 用索引链表做分组：head[r] 指向根 r 链表的第一个元素
        let mut head = vec![usize::MAX; n];
        let mut next = vec![usize::MAX; n];
        for i in 0..n {
            let r = dsu.find(i);
            next[i] = head[r];
            head[r] = i;
        }

        let mut count: HashMap<i32, u32> = HashMap::new();
        let mut ans = 0i32;

        for r in 0..n {
            let h = head[r];
            if h == usize::MAX { continue; }

            // 单元素组：直接比较（不用走 HashMap）
            if next[h] == usize::MAX {
                if source[h] != target[h] { ans += 1; }
                continue;
            }

            // 多元素组：bucket 计数
            count.clear();
            let mut i = h;
            let mut size = 0i32;
            loop {
                *count.entry(source[i]).or_insert(0) += 1;
                size += 1;
                let nx = next[i];
                if nx == usize::MAX { break; }
                i = nx;
            }

            let mut matched = 0i32;
            let mut i = h;
            loop {
                if let Some(c) = count.get_mut(&target[i]) {
                    if *c > 0 { *c -= 1; matched += 1; }
                }
                let nx = next[i];
                if nx == usize::MAX { break; }
                i = nx;
            }
            ans += size - matched;
        }

        ans
    }
}