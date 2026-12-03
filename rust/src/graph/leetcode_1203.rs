struct Solution;

use std::cmp::Reverse;
use std::collections::{
    BinaryHeap,
    HashSet,
    VecDeque,
};

impl Solution {
    // 法一：双层拓朴排序
    pub fn sort_items(n: i32, m: i32, group: Vec<i32>, before_items: Vec<Vec<i32>>) -> Vec<i32> {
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
}