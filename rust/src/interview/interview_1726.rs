struct Solution;

use std::collections::HashMap;

impl Solution {
    fn fmt_pair(i: usize, j: usize, inter: usize, r#union: usize) -> String {
        debug_assert!(r#union > 0);
        let scaled = (inter as u64 * 20000 + r#union as u64) / (2 * r#union as u64);
        format!("{},{}: {}.{:04}", i, j, scaled / 10000, scaled % 10000)
    }

    #[cfg(any())]
    // 法一：暴力枚举 + 双指针
    pub fn compute_similarities(docs: Vec<Vec<i32>>) -> Vec<String> {
        use std::cmp::Ordering;
        // 暴力枚举：O(N^2 * L)
        fn brute(docs: &[Vec<i32>]) -> Vec<String> {
            let n = docs.len();
            // 预先排序
            let sorted: Vec<Vec<i32>> = docs.iter()
                .map(|d| {
                    let mut v = d.clone();
                    v.sort_unstable();
                    v
                })
                .collect();

            let mut ans = Vec::new();
            for i in 0..n {
                for j in (i + 1)..n {
                    let (a, b) = (&sorted[i], &sorted[j]);
                    let (mut p, mut q, mut inter) = (0, 0, 0);
                    while p < a.len() && q < b.len() {
                        match a[p].cmp(&b[q]) {
                            Ordering::Equal => { inter += 1; p += 1; q += 1; },
                            Ordering::Less => { p += 1; },
                            Ordering::Greater => { q += 1; }
                        }
                    }
                    if inter > 0 {
                        let r#union = a.len() + b.len() - inter;
                        ans.push(Solution::fmt_pair(i, j, inter, r#union));
                    }
                }
            }

            ans
        }

        if docs.len() < 2 { vec![] } else { brute(&docs) }
    }

    // 法二：倒排索引
    pub fn compute_similarities(docs: Vec<Vec<i32>>) -> Vec<String> {
        
        fn inverted(docs: &[Vec<i32>]) -> Vec<String> {
            // word -> 出现它的文档下标列表
            let mut word_to_docs: HashMap<i32, Vec<usize>> = HashMap::new();
            for (i, doc) in docs.iter().enumerate() {
                for &w in doc {
                    word_to_docs.entry(w).or_default().push(i);
                }
            }

            // 只对有公共词的文档对计数，天然满足稀疏性
            let mut inter_count: HashMap<(usize, usize), usize> = HashMap::new();
            for ids in word_to_docs.values() {
                for a in 0..ids.len() {
                    for b in (a + 1)..ids.len() {
                        *inter_count.entry((ids[a], ids[b])).or_insert(0) += 1;
                    }
                }
            }

            // 排序保证输出稳定，便于测试对比
            let mut pairs: Vec<_> = inter_count.into_iter().collect();
            pairs.sort_unstable_by_key(|&(k, _)| k);

            pairs.into_iter()
                .map(|((i, j), inter)| {
                    let r#union = docs[i].len() + docs[j].len() - inter;
                    Solution::fmt_pair(i, j, inter, r#union)
                })
                .collect()
        }

        if docs.is_empty() { vec![] } else { inverted(&docs) }
    }
}