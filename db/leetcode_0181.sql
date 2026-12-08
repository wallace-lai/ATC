/*

-- 法一：多表连接 + 自连接 SELF JOIN
SELECT a.name AS 'Employee'
FROM Employee AS a
JOIN Employee AS b ON a.managerId = b.id
WHERE a.salary > b.salary;

*/

-- 法二：笛卡尔积 + WHERE语句
SELECT a.name AS 'Employee'
FROM Employee AS a, Employee as b
WHERE a.managerId = b.id AND a.salary > b.salary;