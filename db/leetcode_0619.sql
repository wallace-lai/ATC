
-- 法一：分组聚合 + HAVING + MAX
-- 思路：先筛选出单一数字，再在外层用 MAX() 取最大
-- MAX() 会对空集返 NULL，天然满足题目没有单一数字时返 NULL 的要求

SELECT MAX(num) AS 'num'
FROM (
    SELECT num
    FROM MyNumbers
    GROUP BY num
    HAVING COUNT(*) = 1
) AS single_numbers;

-- 法二：分组聚合 + ORDER BY + LIMIT 1 + IFNULL
-- 思路：对单一数字降序排列，取第一行，使用 IFNULL 处理一行都没有的情况

SELECT IFNULL(
    (
        SELECT num
        FROM MyNumbers
        GROUP BY num
        HAVING COUNT(*) = 1
        ORDER BY num DESC
        LIMIT 1
    ),
    NULL
) AS 'num';

-- 法三：子查询
-- 思路：先找出所有单一数字的集合，再从原表中取这些数字的最大值

SELECT MAX(num) AS 'num'
FROM MyNumbers
WHERE num IN (
    SELECT num
    FROM MyNumbers
    GROUP BY num
    HAVING COUNT(*) = 1
);
