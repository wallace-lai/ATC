/*

-- 法一：聚合与分组 + GROUP BY + MIN
-- 思路：
-- 1. 分组：使用 GROUP BY player_id 将同一个玩家的所有登录记录归为一组
-- 2. 取最小值：对每一组内的 event_date 使用 MIN() 聚合函数，得到的就是该玩家最早的登录日期。

SELECT
    player_id,
    MIN(event_date) AS first_login
FROM Activity
GROUP BY player_id;

*/

-- 法二：窗口函数 + RANK()
-- 思路：
-- 1. 使用 RANK() 或 DENSE_RANK() 窗口函数，按 player_id 分区（PARTITION BY），并按 event_date 升序排列。
-- 2. 这会为每个玩家的每次登录记录生成一个排名，最早的一次登录排名为 1
-- 3. 将上述查询作为临时表，在外层查询中筛选出排名为 1 的记录

-- 注意：如果将 rnk 改为 rank 会报错，因为 rank 在 SQL 中是保留关键字

SELECT
    player_id,
    event_date AS first_login
FROM (
    SELECT
        player_id,
        event_date,
        DENSE_RANK() OVER(PARTITION BY player_id ORDER BY event_date) AS 'rnk'
    FROM Activity
) AS temp
WHERE rnk = 1;