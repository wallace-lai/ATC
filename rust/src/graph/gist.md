# 图论

## 单源最短路径 - Dijkstra算法

定义：

Dijkstra 算法是一种用于求单源最短路径的经典贪心算法：给定一个带权图和一个起点 s ，它能算出从 s 到其他所有顶点的最短路径长度（也可以记录路径）。


思路：

维护每个顶点当前已知的**从起点到它的最短距离**：

1. 初始化：起点距离为 0 ，其他顶点距离为无穷大；
2. 每次从尚未确定最短距离的顶点中，选出当前距离最小的顶点 u；
3. 把 u 的最短距离视为已确定；
4. 用 u 去“松弛”它的邻居 v；
   1. 如果 dist[u] + w(u, v) < dist[v]，就更新 dist[v]
5. 重复直到所有可达顶点都被处理；

模板 - 只维护最短距离：

```rust
// 邻接表：adj[u] = Vec<(v, w)>
fn dijkstra(adj: &[Vec<(usize, u64)>], start: usize) -> Vec<u64> {
    const INF: u64 = u64::MAX;
    let n = adj.len();
    let mut dist = vec![INF; n];
    let mut heap = BinaryHeap::new();

    // 将起点入堆
    dist[start] = 0;
    // (d, u) - d 为从起点到 u 的最短距离，u 为当前遍历的节点
    heap.push(Reverse((0, start)));

    while let Some(Reverse((d, u))) = heap.pop() {
        // 懒删除：堆里可能有过时的条目
        if d > dist[u] { continue; }

        for &(v, w) in &adj[u] {
            let nd = d + w;
            if nd < dist[v] {
                dist[v] = nd;
                heap.push(Reverse((nd, v)));
            }
        }
    }

    dist
}
```

模板 - 维护最短距离和路径：

```rust
fn dijkstra_with_path(
    adj: &[Vec<(usize, u64)>],
    start: usize
) -> (Vec<u64>, Vec<Option<usize>>) {
    const INF: u64 = u64::MAX;
    let n = adj.len();
    let mut dist = vec![INF; n];
    // prev[i] 用于记录到达节点 i 的父节点
    let mut prev = vec![None; n];
    let mut heap = BinaryHeap::new();

    dist[start] = 0;
    heap.push(Reverse((0, start)));

    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u] { continue; }

        for &(v, w) in &adj[u] {
            let nd = d + w;
            if nd < dist[v] {
                dist[v] = nd;
                prev[v] = Some(u);
                heap.push(Reverse((nd, v)));
            }
        }
    }

    (dist, prev)
}

// v 是终点
fn build_path(prev: &[Option<usize>], mut v: usize) -> Vec<usize> {
    let mut path = vec![];
    loop {
        path.push(v);
        match prev[v] {
            Some(p) => { v = p },
            None => { break },
        }
    }
    path.reverse();
    path
}
```

## 分层图最短路径（状态空间扩展）

```rust
// leetcode_3970.rs
// 法一：状态空间扩展 / 分层图最短路径
// 扩展 Dijstra 算法中的状态定义，将状态扩展为二元组 (u, 以节点u结尾的连续相同字符数c)
pub fn shortest_path(n: i32, edges: Vec<Vec<i32>>, labels: String, k: i32) -> i32 {
    const INF: u64 = u64::MAX;
    let n = n as usize;
    // 一条简单路径最多经过 n 个节点，连续相同字符数最多为 n
    let k = (k as usize).min(n);
    let labels = labels.as_bytes();

    // 构建邻接表
    let mut adj = vec![vec![]; n];
    for e in edges.iter() {
        let (u, v, w) = (e[0] as usize, e[1] as usize, e[2] as u64);
        adj[u].push((v, w));
    }

    // dist[u][c] - 到达节点 u 且路径末尾恰好有 c 个连续相同字符时的最小总边权
    let mut dist = vec![vec![INF; k + 1]; n];
    let mut heap = BinaryHeap::new();

    // 起点入堆
    dist[0][1] = 0;
    heap.push(Reverse((0, 0, 1)));  // (距离，节点，连续字符数)

    while let Some(Reverse((d, u, c))) = heap.pop() {
        if d > dist[u][c] { continue; }
        if u == n - 1 { return d as i32; }

        for &(v, w) in &adj[u] {
            let next_c = if labels[v] == labels[u] { c + 1 } else { 1 };
            if next_c > k { continue; } // 连续字符数大于 K，剪枝

            let nd = d + w;
            if nd < dist[v][next_c] {
                dist[v][next_c] = nd;
                heap.push(Reverse((nd, v, next_c)));
            }
        }
    }

    // 在终点 n-1 的所有合法连续数中取最小值
    let ans = (1..=k).map(|k| dist[n - 1][k]).min().unwrap();
    if ans == INF { -1 } else { ans as i32 }
}
```

## 拓扑排序（标准版——单层约束）

```rust
// leetcode_0201.rs
fn find_order(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> Vec<i32> {
    let n = num_courses as usize;

    // 构建 邻接表 + 入度
    let mut graph: Vec<Vec<usize>> = vec![vec![]; n];
    let mut indeg: Vec<usize> = vec![0; n];
    for p in prerequisites.iter() {
        let (to, from) = (p[0] as usize, p[1] as usize);
        graph[from].push(to);
        indeg[to] += 1;
    }

    // 用 Vec 当队列，head 指针出队，将入度为 0 的节点入队列
    let mut head = 0;
    let mut queue: Vec<usize> = (0..n).filter(|&i| indeg[i] == 0).collect();
    let mut order = Vec::with_capacity(n);

    while head < queue.len() {
        let curr = queue[head];
        head += 1;

        order.push(curr as i32);
        for &next in &graph[curr] {
            indeg[next] -= 1;
            if indeg[next] == 0 {
                // 入度减到 0 以后可以入队
                queue.push(next);
            }
        }
    }

    if order.len() == n { order } else { Vec::new() }
}
```

## 拓扑排序（双层依赖）

双层依赖：

1. 项目层依赖：由 `beforeItems` 直接给出。如果项目 `A` 依赖项目 `B`，那么 `B` 必须在 `A` 之前。

2. 分组层依赖：这是从项目层派生出来的。如果项目 `A`（属于组 `G_A`）依赖项目 `B`（属于组 `G_B`），且 `G_A != G_B`，那么 `G_B` 整个组都必须在 `G_A` 组之前完成。这是保证同组项目相邻的关键。


```rust
// leetcode_1203.rs
fn sort_items(n: i32, m: i32, group: Vec<i32>, before_items: Vec<Vec<i32>>) -> Vec<i32> {
    // 总共 n 个项目，m 个分组
    let n = n as usize;
    let m = m as usize;

    // 1. 为未分组的项目分配虚拟组 ID
    let mut group_id: Vec<usize> = Vec::with_capacity(n);
    let mut next_group = m;
    for &g in group.iter() {
        if g == -1 {
            group_id.push(next_group);
            next_group += 1;
        } else {
            group_id.push(g as usize);
        }
    }
    let total_groups = next_group;

    // 2. 构建项目约束图 + 组约束图
    let mut item_graph: Vec<Vec<usize>> = vec![vec![]; n];
    let mut item_indeg: Vec<usize> = vec![0; n];

    let mut group_graph: Vec<HashSet<usize>> = vec![HashSet::new(); total_groups];
    let mut group_indeg: Vec<usize> = vec![0; total_groups];

    for i in 0..n {
        for &j in &before_items[i] {
            // 项目依赖： j --> i
            let j = j as usize;
            item_graph[j].push(i);
            item_indeg[i] += 1;

            // 组依赖：仅跨组建边，HashSet去重
            // 项目 i 依赖项目 j，如果二者不在同一个组内，则
            // 项目 i 的组依赖了项目 j 的组
            let (gj, gi) = (group_id[j], group_id[i]);
            if gj != gi && group_graph[gj].insert(gi) {
                group_indeg[gi] += 1;
            }
        }
    }

    // 3. 组图拓扑排序，得到每个组的排名
    let mut group_rank: Vec<usize> = vec![usize::MAX; total_groups];
    let mut queue: VecDeque<usize> = (0..total_groups).filter(|&g| group_indeg[g] == 0).collect();
    let mut rank = 0;

    while let Some(curr) = queue.pop_front() {
        // group_rank 保存了每个组的排名
        group_rank[curr] = rank;
        rank += 1;

        for &next in &group_graph[curr] {
            group_indeg[next] -= 1;
            if group_indeg[next] == 0 {
                queue.push_back(next);
            }
        }
    }
    // 组图存在环 --> 无解
    if rank != total_groups { return Vec::new(); }

    // 4. 项目图拓扑排序（优先队列按组排名）
    // 堆元素 (group_rank, item_id)，Reverse使其成为最小堆
    let mut pq: BinaryHeap<Reverse<(usize, usize)>> = (0..n)
        .filter(|&i| item_indeg[i] == 0)
        .map(|i| Reverse((group_rank[group_id[i]], i)))
        .collect();
    let mut ans = Vec::with_capacity(n);

    while let Some(Reverse((_, curr))) = pq.pop() {
        ans.push(curr as i32);

        for &next in &item_graph[curr] {
            item_indeg[next] -= 1;
            if item_indeg[next] == 0 {
                pq.push(Reverse((group_rank[group_id[next]], next)));
            }
        }
    }

    if ans.len() == n { ans } else { Vec::new() }
}
```