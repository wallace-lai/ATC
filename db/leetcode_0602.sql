
-- 法一：UNION ALL 归一化 + GROUP BY
-- 思路：利用 UNION ALL 将 requester_id 和 accepter_id 合并成一列，这样每个用户每有一位好友，就会在新列表中出现一次，直接计数即可

WITH all_ids AS (
    SELECT requester_id AS id FROM RequestAccepted
    UNION ALL
    SELECT accepter_id AS id FROM RequestAccepted
)
SELECT id, COUNT(*) AS num
FROM all_ids
GROUP BY id
ORDER BY num DESC
LIMIT 1;

-- 法二：UNION ALL 归一化 + RANK()
-- 思路：如果需要应对进阶问题（多人并列好友数最多），可以
-- 在方法一的基础上，将 LIMIT 1 替换为窗口函数排名筛选。

WITH all_ids AS (
    SELECT requester_id AS id FROM RequestAccepted
    UNION ALL
    SELECT accepter_id AS id FROM RequestAccepted
),
ranked AS (
    SELECT
        id,
        COUNT(*) AS num,
        RANK() OVER (ORDER BY COUNT(*) DESC) AS 'rk'
    FROM all_ids
    GROUP BY id
)
SELECT id, num
FROM ranked
WHERE rk = 1;

-- 法三：分别统计后 UNION ALL + SUM
-- 思路：先分别统计每个用户作为请求者和接受者的次数，然后将两份统计结果合并，最后按用户 ID 分组求和

SELECT id, SUM(cnt) AS num
FROM (
    SELECT requester_id AS id, COUNT(*) AS cnt FROM RequestAccepted GROUP BY requester_id
    UNION ALL
    SELECT accepter_id AS id, COUNT(*) AS cnt FROM RequestAccepted GROUP BY accepter_id
) AS combined
GROUP BY id
ORDER BY num DESC
LIMIT 1;