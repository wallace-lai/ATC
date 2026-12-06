struct Solution;

use std::collections::HashMap;

impl Solution {
    // 法一：有向图上的欧拉路径
    // 由于节点个数可能很大，需要使用 HashMap来存储邻接表和度数，而不是数组
    pub fn valid_arrangement(pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        // 构建邻接表，并统计出入度差（out - in）
        let mut graph: HashMap<i32, Vec<i32>> = HashMap::new();
        let mut degdif: HashMap<i32, i32> = HashMap::new();
        for pair in pairs.iter() {
            let (u, v) = (pair[0], pair[1]);
            graph.entry(u).or_default().push(v);
            // 对于 u 来说，degdif值 +1；对于 v 来说，degdif值 -1
            *degdif.entry(u).or_insert(0) += 1;
            *degdif.entry(v).or_insert(0) -= 1;
        }

        // 寻找起点：出度比入度大 1 的节点（defdif == 1）
        // 若不存在（说明存在欧拉回路，而非欧拉路径），则从
        // 任意有边的点开始即可（题目保证有解）
        let mut start = pairs[0][0];
        for (&node, &diff) in degdif.iter() {
            if diff == 1 {
                start = node;
                break;
            }
        }

        // Hierholzer 算法求解欧拉路径
        let mut circuit = Vec::new();
        Self::dfs(start, &mut graph, &mut circuit);

        // circuit 是节点的逆序路径，反转后构造结果
        circuit.reverse();
        let mut ans = Vec::with_capacity(pairs.len());
        for i in 1..circuit.len() {
            ans.push(vec![circuit[i - 1], circuit[i]]);
        }
        ans
    }

    // 迭代或者递归 DFS
    fn dfs(node: i32, graph: &mut HashMap<i32, Vec<i32>>, circuit: &mut Vec<i32>) {
        // 使用 while 循环和 pop 模拟删除边的操作
        while let Some(neighbors) = graph.get_mut(&node) {
            if let Some(next) = neighbors.pop() {
                Self::dfs(next, graph, circuit);
            } else {
                break;
            }
        }
        circuit.push(node);
    }
}