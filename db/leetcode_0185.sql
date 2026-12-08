/*

-- 法一：窗口函数
-- 思路：使用窗口函数对每个部门内的员工薪资进行排名，然后筛选出前三名

WITH ranked AS (
    SELECT
        departmentId,
        name,
        salary,
        DENSE_RANK() OVER (PARTITION BY departmentId ORDER BY salary DESC) AS rnk
    FROM Employee
)
SELECT
    d.name AS Department,
    r.name AS Employee,
    r.salary AS Salary
FROM ranked r
JOIN Department d ON r.departmentId = d.id
WHERE r.rnk <= 3;

*/

/* 

-- 法二：相关子查询 + COUNT(DISTINCT)
-- 思路：如果无法使用窗口函数，可以用“数一数比当前薪资更高的不同薪资有几个”来判断

SELECT
    d.name AS Department,
    e.name AS Employee,
    e.salary AS Salary
FROM Employee e
JOIN Department d ON e.departmentId = d.id
WHERE (
    SELECT COUNT(DISTINCT e2.salary)
    FROM Employee e2
    WHERE e2.departmentId = e.departmentId
      AND e2.salary > e.salary
) < 3;

*/

-- 法三：自连接 + GROUP BY + HAVING

SELECT
    d.name AS Department,
    e1.name AS Employee,
    e1.salary AS Salary
FROM Employee e1
JOIN Employee e2
    ON e1.departmentId = e2.departmentId
   AND e1.salary <= e2.salary
JOIN Department d ON e1.departmentId = d.id
GROUP BY e1.id
HAVING COUNT(DISTINCT e2.salary) <= 3;