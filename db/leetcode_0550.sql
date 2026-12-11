
-- 法一：聚合与分组 + 左连接
-- 思路：
-- 1. 首登日：子查询按 player_id 分组，用 MIN(event_date) 得到每个玩家的首次登录日期。
-- 2. 左连接匹配：将上述结果与原表 Activity 进行 LEFT JOIN，连接条件是 player_id 相同 且 原表日期 = 首登日 + 1天。
-- 3. 计算比率：左连接会保留所有玩家。对于次日登录的玩家，连接后的右表字段（如 b.event_date）非空；否则为 NULL。
-- 因此，AVG(b.event_date IS NOT NULL) 或 COUNT(b.event_date) / COUNT(a.player_id) 就能直接算出比例，
-- 最后用 ROUND 保留两位小数。

SELECT ROUND(AVG(b.event_date IS NOT NULL), 2) AS fraction
FROM (
    SELECT player_id, MIN(event_date) AS event_date
    FROM Activity
    GROUP BY player_id
) AS a
LEFT JOIN Activity AS b
    ON a.player_id = b.player_id
    AND b.event_date = DATE_ADD(a.event_date, INTERVAL 1 DAY);

-- 法二：窗口函数
-- 思路：
-- 1. 用 LEAD(event_date) OVER(PARTITION BY player_id ORDER BY event_date) 获取每个玩家下一次的登录日期。
-- 2. 用 RANK() 或 ROW_NUMBER() 为每个玩家的登录记录按日期排序，首次登录的排名为 1。
-- 3. 在外层查询中，只筛选排名为 1 的行，然后判断 LEAD 得到的下一次日期是否恰好比当前日期大 1 天。统计满足条件的玩家数，除以总人数即可。

WITH RankedActivity AS (
    SELECT 
        player_id,
        event_date,
        LEAD(event_date) OVER(PARTITION BY player_id ORDER BY event_date) AS next_date,
        RANK() OVER(PARTITION BY player_id ORDER BY event_date) AS rk
    FROM Activity
)
SELECT ROUND(
    COUNT(DISTINCT IF(DATEDIFF(next_date, event_date) = 1, player_id, NULL)) 
    / COUNT(DISTINCT player_id), 2
) AS fraction
FROM RankedActivity
WHERE rk = 1;

-- 法三：窗口函数
-- 思路：
-- 1. 用 ROW_NUMBER() 给每个玩家的登录记录排序（rn）
-- 2. 用 LAG(event_date) 获取上一次的登录日期（prev_date）
-- 3. 筛选出 rn = 2 的行（即第二次登录），然后判断 DATEDIFF(event_date, prev_date) = 1 是否成立。
-- 如果成立，说明第二次登录就是首次登录的次日

WITH T AS (
    SELECT 
        player_id,
        event_date,
        LAG(event_date) OVER(PARTITION BY player_id ORDER BY event_date) AS prev_date,
        ROW_NUMBER() OVER(PARTITION BY player_id ORDER BY event_date) AS rn
    FROM Activity
)
SELECT ROUND(
    COUNT(DISTINCT IF(DATEDIFF(event_date, prev_date) = 1, player_id, NULL)) 
    / (SELECT COUNT(DISTINCT player_id) FROM Activity), 2
) AS fraction
FROM T
WHERE rn = 2;

-- 法四：子查询
-- 思路：
-- 1. 子查询直接生成一个“目标集合”：所有玩家的 (player_id, 首登日 + 1天)
-- 2. 外层查询统计有多少条原始记录恰好落在这个目标集合中。因为 (player_id, event_date) 是主键，每条匹配的记录就代表一个满足条件的玩家。
-- 3. 将匹配的玩家数除以总玩家数

SELECT ROUND(
    COUNT(*) / (SELECT COUNT(DISTINCT player_id) FROM Activity), 2
) AS fraction
FROM Activity
WHERE (player_id, event_date) IN (
    SELECT player_id, DATE_ADD(MIN(event_date), INTERVAL 1 DAY)
    FROM Activity
    GROUP BY player_id
);