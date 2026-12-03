struct Solution;

impl Solution {
    // 法一：BFS 拓扑排序
    pub fn find_order(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> Vec<i32> {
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
}