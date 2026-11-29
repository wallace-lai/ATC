struct Solution;

use std::collections::{
    HashMap,
    HashSet,
    VecDeque
};

impl Solution {

    // 生成一个单词的所有合法邻居
    fn neighbors(word: &str, word_set: &HashSet<String>) -> Vec<String> {
        let mut b = word.as_bytes().to_vec();
        let mut ans = Vec::new();

        for i in 0..b.len() {
            let orig = b[i];
            for c in b'a'..=b'z' {
                if c == orig { continue; }
                b[i] = c;
                if let Ok(s) = std::str::from_utf8(&b) {
                    // 用 get 复用 HashSet 中的字符串所有权
                    if let Some(w) = word_set.get(s) {
                        ans.push(w.clone());
                    }
                }
            }
            b[i] = orig;
        }

        ans
    }

    // 法一：父节点映射 + DFS 回溯
    pub fn find_ladders(beg: String, end: String, list: Vec<String>) -> Vec<String> {
        
        // BFS 建立父节点映射 + DFS 回溯，返回所有最短路径
        fn find_ladders_all(
            beg: String,
            end: String,
            list: Vec<String>
        ) -> Vec<Vec<String>> {
            let word_set: HashSet<String> = list.into_iter().collect();
            if !word_set.contains(&end) { return vec![]; }
            if beg == end { return vec![vec![beg]]; }

            // parents[word] = 所有能一步到达 word 的前驱（均来自同一最短层）
            let mut parents: HashMap<String, Vec<String>> = HashMap::new();
            let mut visited: HashSet<String> = HashSet::new();
            visited.insert(beg.clone());

            let mut q = VecDeque::new();
            q.push_back(beg.clone());

            let mut found = false;

            // 逐层 BFS
            while !q.is_empty() && !found {
                let len = q.len();
                // 本层新发现的节点先存在这里，层遍历结束后再并入 visited
                // 这样同一层的多个前驱都能被记录进 parents 里
                let mut level_visited: HashSet<String> = HashSet::new();

                for _ in 0..len {
                    let curr = q.pop_front().unwrap();
                    for next in Solution::neighbors(&curr, &word_set) {
                        if visited.contains(&next) { continue; }
                        if next == end { found = true; }

                        // 同一层只入队列一次
                        if !level_visited.contains(&next) {
                            level_visited.insert(next.clone());
                            q.push_back(next.clone());
                        }

                        // 关键：无论是否本层第一次见到 next，都记录 curr 作为其前驱
                        parents.entry(next).or_default().push(curr.clone());
                    }
                }

                for w in level_visited {
                    visited.insert(w);
                }
            }

            if !found { return vec![]; }

            // 从 end 回溯到 beg
            let mut ans: Vec<Vec<String>> = Vec::new();
            let mut path: Vec<String> = vec![end.clone()];

            fn dfs(
                word: &str,
                beg: &str,
                parents: &HashMap<String, Vec<String>>,
                path: &mut Vec<String>,
                ans: &mut Vec<Vec<String>>
            ) {
                if word == beg {
                    let mut p = path.clone();
                    p.reverse();
                    ans.push(p);
                    return;
                }

                if let Some(ps) = parents.get(word) {
                    for p in ps {
                        path.push(p.clone());
                        dfs(p, beg, parents, path, ans);
                        path.pop();
                    }
                }
            }

            dfs(&end, &beg, &parents, &mut path, &mut ans);
            ans
        }

        let ret = find_ladders_all(beg, end, list);
        if ret.is_empty() { vec![] } else { ret[0].clone() }
    }
}