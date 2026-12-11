
-- 法一：LEFT JOIN + OR条件
-- 思路：
-- 1. 左连接：以 Employee 为主表，LEFT JOIN Bonus 表，连接键是 empId。这样，
-- 即使员工在 Bonus 表中没有记录，其信息也会被保留，对应的 bonus 字段为 NULL
-- 2. 条件筛选：在 WHERE 子句中，使用 OR 连接两个条件：
--     a. bonus < 1000：筛选出有奖金但金额不足 1000 的员工
--     b. bonus IS NULL：筛选出没有奖金记录的员工

SELECT 
    e.name, 
    b.bonus
FROM Employee e
LEFT JOIN Bonus b ON e.empId = b.empId
WHERE b.bonus < 1000 OR b.bonus IS NULL;

-- 法二：LEFT JOIN + IFNULL / COALESCE
-- 思路：将 NULL 值在筛选时“转换”为一个不影响结果的数值（比如 0），从而
-- 用一个简单的比较条件就能同时覆盖“奖金低”和“无奖金”两种情况
-- 1. 同样使用 LEFT JOIN 保留所有员工。
-- 2. 使用 IFNULL(bonus, 0) （MySQL）或 COALESCE(bonus, 0) 
-- （标准SQL）函数。如果 bonus 是 NULL，就把它当作 0 来处理
-- 3. 直接用 IFNULL(bonus, 0) < 1000 进行筛选。因为 0 < 1000 为真，
-- 所以“无奖金”的员工也会被自动包含进来

SELECT 
    e.name, 
    b.bonus
FROM Employee e
LEFT JOIN Bonus b USING (empId)
WHERE IFNULL(b.bonus, 0) < 1000;

-- 法三：UNION ALL
-- 思路：使用 UNION ALL 提供了一种“分而治之”的视角，
-- 将“有奖金但低”和“无奖金”两类员工分开查询再合并
-- 1. 第一部分：连接两表，筛选出 bonus < 1000 的员工
-- 2. 第二部分：从 Employee 表中找出 empId 不在 Bonus 表中的员工（即没有奖金记录），
-- 他们的 bonus 在结果中输出为 NULL
-- 3. 用 UNION ALL 将两部分结果合并

-- 第一部分：有奖金但少于1000的员工
SELECT e.name, b.bonus
FROM Employee e
JOIN Bonus b ON e.empId = b.empId
WHERE b.bonus < 1000

UNION ALL

-- 第二部分：完全没有奖金记录的员工
SELECT e.name, NULL AS bonus
FROM Employee e
WHERE e.empId NOT IN (SELECT empId FROM Bonus);