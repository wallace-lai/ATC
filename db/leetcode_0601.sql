
-- 法一：经典分组技巧 id - ROW_NUMBER()
-- 思路：如果一组 id 是连续的，那么用 id 减去它在该组内的行号 (ROW_NUMBER())，
-- 得到的差值将是一个常数。一旦 id 出现中断，这个差值就会改变，从而可以作为分组的依据。

WITH FilteredStadium AS (
    SELECT 
        id, 
        visit_date, 
        people,
        id - ROW_NUMBER() OVER (ORDER BY id) AS group_id
    FROM Stadium
    WHERE people >= 100
)
SELECT id, visit_date, people
FROM FilteredStadium
WHERE group_id IN (
    SELECT group_id
    FROM FilteredStadium
    GROUP BY group_id
    HAVING COUNT(*) >= 3
)
ORDER BY visit_date;

-- 法二：滑动窗口
-- 思路：检查每一行是否属于某个满足条件的连续3天窗口
-- 1. 对于每一行，分别检查以它开头、居中、结尾的三个连续3行窗口
-- 2. 只要任意一个窗口内 people >= 100的行数正好为3，当前行就符合条件

WITH WindowCheck AS (
    SELECT
        id,
        visit_date,
        people,
        SUM(people >= 100) OVER (ORDER BY id RANGE BETWEEN CURRENT ROW AND 2 FOLLOWING) AS f1,
        SUM(people >= 100) OVER (ORDER BY id RANGE BETWEEN 1 PRECEDING AND 1 FOLLOWING) AS f2,
        SUM(people >= 100) OVER (ORDER BY id RANGE BETWEEN 2 PRECEDING AND CURRENT ROW) AS f3
    FROM Stadium
)
SELECT id, visit_date, people
FROM WindowCheck
WHERE f1 = 3 OR f2 = 3 OR f3 = 3
ORDER BY visit_date;
