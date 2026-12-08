/*

-- 法一：窗口函数
-- 思路：使用窗口函数对每个部门内的员工薪资进行排名，然后筛选出第一名

SELECT
    d.name AS 'Department',
    e.name AS 'Employee',
    e.salary AS 'Salary'
FROM (
    SELECT *,
        DENSE_RANK() OVER(PARTITION BY departmentId ORDER BY salary DESC) AS 'rank'
    FROM Employee
) AS e
JOIN Department AS d ON e.departmentId = d.id
WHERE e.rank = 1;

*/

/*

-- 法二：多字段 IN 查询
-- 思路：先找出每个部门的最高工资，再拿着这个结果去员工表里匹配

SELECT
    d.name AS 'Department',
    e.name AS 'Employee',
    e.salary AS 'Salary'
FROM Employee as e
JOIN Department AS d ON e.departmentId = d.id
WHERE (e.departmentId, e.salary) IN (
    SELECT departmentId, MAX(salary)
    FROM Employee
    GROUP BY departmentId
);

*/

/*

-- 法三：相关子查询
-- 思路：通过逐行比较，为每一行员工数据检查其薪资是否等于所在部门的最高薪资

SELECT
    d.name AS 'Department',
    e.name AS 'Employee',
    e.salary AS 'Salary'
FROM Employee as e
JOIN Department AS d ON e.departmentId = d.id
WHERE e.salary = (
    SELECT MAX(salary)
    FROM Employee
    WHERE departmentId = e.departmentId
);

*/

-- 法四：临时表连接
-- 思路：先将每个部门的最高薪资计算出来，存为一个临时表，再通过连接操作筛选员工

SELECT 
    d.name AS Department,
    e.name AS Employee,
    e.salary AS Salary
FROM Employee AS e
JOIN Department AS d ON e.departmentId = d.id
JOIN (
    SELECT departmentId, MAX(salary) AS 'max_salary'
    FROM Employee
    GROUP BY departmentId
) AS dept_max
ON e.departmentId = dept_max.departmentId
AND e.salary = dept_max.max_salary;
