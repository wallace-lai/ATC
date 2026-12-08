/*

-- 法一：自连接
-- 思路：这是最经典、也是数据库兼容性最好的思路。
-- 将 Weather 表分别赋予“今天”（w1）和“昨天”（w2）两个角色，然后
-- 在连接条件中锁定“日期相差1天”的关系，再筛选温度更高的记录。

SELECT w1.id
FROM Weather w1
INNER JOIN Weather w2 ON DATEDIFF(w1.recordDate, w2.recordDate) = 1
WHERE w1.temperature > w2.temperature;

*/

-- 法二：窗口函数 + LAG
-- 思路：窗口函数是更现代的思路，它不依赖自连接，而是
-- 直接“向上看一行”，取到前一行的日期和温度进行比较

WITH prev_weather AS (
    SELECT
        id,
        recordDate,
        temperature,
        LAG(recordDate) OVER (ORDER BY recordDate) AS prev_date,
        LAG(temperature) OVER (ORDER BY recordDate) AS prev_temp
    FROM Weather
)
SELECT id
FROM prev_weather
WHERE recordDate = DATE_ADD(prev_date, INTERVAL 1 DAY)
AND temperature > prev_temp;