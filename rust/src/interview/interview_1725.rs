struct Solution;

use std::collections::HashMap;

#[derive(Default)]
struct Node {
    // 关键限定：
    // 1. 单词只包含26个小写英文字母
    // 2. next[i] == 0 表示无子节点（0号是根，真实节点索引恒 >= 1）
    next: [u32; 26],    // 存储子节点索引号，0 表示空
    count: u32,         // 以当前字母结束的单词数量
}

pub struct Trie {
    nodes: Vec<Node>,
}

impl Trie {
    pub fn new() -> Self {
        Self {
            nodes: vec![Node::default()]    // 0 号节点为根
        }
    }
    
    // 字节 -> 0..26
    #[inline]
    fn index(c: u8) -> Option<usize> {
        // b < 'a' 时回绕成最大值，被下一步排除
        let i = c.wrapping_sub(b'a');
        (i < 26).then_some(i as usize)
    }

    // 插入单词，重复插入会累加 count
    // 约束：word 只允许小写字母 a - z，否则 panic
    pub fn insert(&mut self, word: &str) {
        let mut curr = 0;
        for &c in word.as_bytes() {
            let i = Self::index(c).expect("word must contain only 'a'..='z' !");
            let next = self.nodes[curr].next[i];
            curr = if next != 0 {
                next as usize
            } else {
                let n = self.nodes.len();
                self.nodes.push(Node::default());
                self.nodes[curr].next[i] = n as u32;
                n
            };
        }
        self.nodes[curr].count += 1;
    }

    // 搜索完整单词是否存在（任意次插入后 count > 0）
    pub fn search(&self, word: &str) -> bool {
        self.walk(word).map_or(false, |n| self.nodes[n].count > 0)
    }

    // 是否存在以 prefix 为前缀的已插入单词
    pub fn starts_with(&self, prefix: &str) -> bool {
        self.walk(prefix).is_some()
    }

    // 可选：查询某单词出现的次数
    pub fn count_of(&self, word: &str) -> u32 {
        self.walk(word).map_or(0, |n| self.nodes[n].count)
    }

    // 可选：删除一次单词（count归零后不再视为单词，但路径保留）
    pub fn delete(&mut self, word: &str) -> bool {
        match self.walk(word) {
            Some(n) if self.nodes[n].count > 0 => {
                self.nodes[n].count -= 1;
                // 返 true 表示确实进行了删除，否则表示所删单词不存在
                true
            },
            _ => false,
        }
    }

    // 沿字节路径走到底，返回终止节点索引
    fn walk(&self, s: &str) -> Option<usize> {
        let mut curr = 0;
        for &c in s.as_bytes() {
            let i = Self::index(c)?;
            let next = self.nodes[curr].next[i];
            if next == 0 {
                return None;
            }
            curr = next as usize;
        }
        Some(curr)
    }
}

impl Default for Trie {
    fn default() -> Self {
        Self::new()
    }
}

impl Solution {
    fn dfs<'a>(
        trie: &Trie,
        word_list: &[&'a str],
        len: usize,
        mat: &mut Vec<&'a str>,
        colnodes: &mut Vec<usize>,
        max_area: &mut usize,
        ans: &mut Vec<String>
    ) {
        // 对称性剪枝：行数超过列数时，转置后必然已经被搜索过了，可以停止
        if mat.len() >= len { return; }

        for &word in word_list {
            // 尝试将 word 作为新的一行加入
            mat.push(word);

            let mut ok = true;
            let mut next_colnodes = colnodes.clone();

            // 检查每一行
            for (col, &c) in word.as_bytes().iter().enumerate() {
                let i = Trie::index(c).unwrap();
                let curr = next_colnodes[col];
                let next = trie.nodes[curr].next[i];

                if next == 0 {
                    // 该列无法在 Trie 中继续，剪枝
                    ok = false;
                    break;
                }
                next_colnodes[col] = next as usize;
            }

            if !ok { mat.pop(); continue; }

            // 检查所有的列是否都已经成为完整单词
            let all_complete = next_colnodes.iter()
                .all(|&node| trie.nodes[node].count > 0);
            if all_complete {
                let area = mat.len() * len;
                if area > *max_area {
                    *max_area = area;
                    *ans = mat.iter().map(|s| s.to_string()).collect();
                }
            }

            // 继续递归下一行
            Self::dfs(trie, word_list, len, mat, &mut next_colnodes, max_area, ans);

            mat.pop();
        }
    }

    pub fn max_rectangle(words: Vec<String>) -> Vec<String> {
        let mut trie = Trie::new();
        let mut groups: HashMap<usize, Vec<&str>> = HashMap::new();

        for w in &words {
            trie.insert(w);
            groups.entry(w.len()).or_default().push(w);
        }

        // 按长度降序，优先尝试较长的单词
        let mut lengths: Vec<usize> = groups.keys().copied().collect();
        lengths.sort_unstable_by(|a, b| b.cmp(a));

        let mut ans = Vec::new();
        let mut mat: Vec<&str> = Vec::new();
        let mut max_area = 0;

        for &len in lengths.iter() {
            // 面积上界剪枝
            if len * len <= max_area { continue; }

            // 行数上界剪枝
            let word_list = &groups[&len];
            if len * word_list.len() <= max_area { continue; }

            // 初始时，每列都从 Trie 的根节点（索引0）开始
            let mut colnodes = vec![0; len];
            mat.clear();

            Self::dfs(&trie, word_list, len, &mut mat, &mut colnodes, &mut max_area, &mut ans);
        }

        ans
    }
}