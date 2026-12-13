
-- 法一：窗口函数
-- 思路：
-- 1. 使用 COUNT(*) OVER(PARTITION BY tiv_2015) 计算每一行在其 tiv_2015 分组中的出现次数，记为 cnt1。
-- 2. 使用 COUNT(*) OVER(PARTITION BY lat, lon) 计算每一行在其 (lat, lon) 分组中的出现次数，记为 cnt2。
-- 3. 在外层查询中，筛选出 cnt1 > 1（tiv_2015 有重复）且 cnt2 = 1（地理位置唯一）的行，然后对 tiv_2016 求和并四舍五入。

SELECT ROUND(SUM(tiv_2016), 2) AS tiv_2016
FROM (
    SELECT 
        tiv_2016,
        COUNT(*) OVER(PARTITION BY tiv_2015) AS cnt1,
        COUNT(*) OVER(PARTITION BY lat, lon) AS cnt2
    FROM Insurance
) AS T
WHERE cnt1 > 1 AND cnt2 = 1;

-- 法二：子查询
-- 思路：
-- 1. 条件一：子查询找出所有出现了不止一次的 tiv_2015 值；
-- 2. 条件二：子查询找出所有只出现了一次的 (lat, lon) 坐标。
-- 3. 外层查询用 WHERE 筛选同时满足这两个条件的行，然后求和

SELECT ROUND(SUM(tiv_2016), 2) AS tiv_2016
FROM Insurance
WHERE tiv_2015 IN (
    SELECT tiv_2015
    FROM Insurance
    GROUP BY tiv_2015
    HAVING COUNT(*) > 1
)
AND (lat, lon) IN (
    SELECT lat, lon
    FROM Insurance
    GROUP BY lat, lon
    HAVING COUNT(*) = 1
);

-- 法三：自连接
/*

思路：
1. 将 Insurance 表自连接（a 和 b），连接条件是 a.tiv_2015 = b.tiv_2015 AND a.pid != b.pid。
这可以确保对于每一个投保人 a，都能找到至少一个其他投保人 b 与其 tiv_2015 相同，从而满足条件一。

2. 同时，通过 AND (a.lat, a.lon) NOT IN (SELECT lat, lon FROM Insurance WHERE pid != a.pid) 
来排除那些与任何其他投保人地理位置相同的行，从而满足条件二

3. 对 a.pid 进行分组（以去除自连接可能产生的重复行），然后对 a.tiv_2016 求和

*/

SELECT ROUND(SUM(a.tiv_2016), 2) AS tiv_2016
FROM Insurance a
WHERE EXISTS (
    SELECT 1 FROM Insurance b 
    WHERE b.tiv_2015 = a.tiv_2015 AND b.pid != a.pid
)
AND NOT EXISTS (
    SELECT 1 FROM Insurance c 
    WHERE c.lat = a.lat AND c.lon = a.lon AND c.pid != a.pid
);