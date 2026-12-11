
-- 法一：子查询
-- 思路：
-- 1. 子查询：GROUP BY managerId，用 HAVING COUNT(*) >= 5 筛选出下属数达标的经理 id。
-- 2. 外层查询：WHERE id IN (子查询结果)，取出这些经理的姓名。

SELECT name
FROM Employee
WHERE id IN (
    SELECT managerId
    FROM Employee
    GROUP BY managerId
    HAVING COUNT(*) >= 5
);

-- 法二：子查询 + JOIN
-- 思路：与法一思路完全一致，只是把“匹配”的方式从 IN 换成了 JOIN

SELECT e.name
FROM Employee e
JOIN (
    SELECT managerId
    FROM Employee
    GROUP BY managerId
    HAVING COUNT(*) >= 5
) AS t
ON e.id = t.managerId;

-- 法三：自连接 + GROUP BY + HAVING
-- 思路：将 Employee 表自连接：一张表当作“经理表”（m），另一张当作“下属表”（e），
-- 连接条件是 m.id = e.managerId。这样，每一行都代表“某经理的一名下属”，
-- 直接按经理的 id（和 name）分组计数即可。

SELECT m.name
FROM Employee m
JOIN Employee e ON m.id = e.managerId
GROUP BY m.id, m.name
HAVING COUNT(e.id) >= 5;