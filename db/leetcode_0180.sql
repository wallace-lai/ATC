/*

-- 法一：自连接
-- 思路：将同一张 Logs 表连接三次，并检查这三行的 id 是否依次递增，num 是否相等

SELECT DISTINCT l1.num AS 'ConsecutiveNums'
FROM Logs l1
JOIN Logs l2 ON l1.id = l2.id - 1 AND l1.num = l2.num
JOIN Logs l3 ON l2.id = l3.id - 1 AND l2.num = l3.num;

*/

/*

-- 法二：窗口函数 + 偏移函数 LAG / LEAD
-- 思路：LAG(num, 1) 获取当前行前一行的 num，LEAD(num, 1) 获取后一行的 num
-- 如果当前行的 num 和前后两行都相等，则它就是一个连续三次出现的数字

SELECT DISTINCT num AS 'ConsecutiveNums'
FROM (
    SELECT num,
        LAG(num, 1) OVER (ORDER BY id) AS prev_num,
        LEAD(num, 1) OVER (ORDER BY id) AS next_num
    FROM Logs
) AS T
WHERE num = prev_num AND num = next_num;

*/

-- 法三：窗口函数 + ROW_NUMBER 函数

SELECT DISTINCT num AS 'ConsecutiveNums'
FROM (
    SELECT num,
        ROW_NUMBER() OVER (ORDER BY id) -
        ROW_NUMBER() OVER (PARTITION BY num ORDER BY id) AS grp
    FROM Logs
) AS T
GROUP BY num, grp
HAVING COUNT(*) >= 3;