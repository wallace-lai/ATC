
-- 法一：GROUP BY + HAVING
-- 思路：直接按 actor_id 和 director_id 进行分组，统计每组的记录数，
-- 然后用 HAVING 筛选出计数大于等于 3 的组合。

SELECT actor_id, director_id
FROM ActorDirector
GROUP BY actor_id, director_id
HAVING COUNT(*) >= 3;

-- 法二：窗口函数 + COUNT() OVER ()
-- 思路：在每一行上计算出该组合的总合作次数，然后再在外层查询中筛选并去重

WITH cooperation_counts AS (
    SELECT
        actor_id,
        director_id,
        COUNT(1) OVER (PARTITION BY actor_id, director_id) AS 'cnt'
    FROM ActorDirector
)
SELECT DISTINCT actor_id, director_id
FROM cooperation_counts
WHERE cnt >= 3;

-- 法三：子查询 + IN / EXISTS
-- 思路：先通过子查询找出所有合作次数达标的组合，再回到原表进行过滤

SELECT actor_id, director_id
FROM ActorDirector
WHERE timestamp IN (
    SELECT MAX(timestamp)
    FROM ActorDirector
    GROUP BY actor_id, director_id
    HAVING COUNT(*) >= 3
);
