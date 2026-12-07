/*

-- 法一：子查询 + LIMIT语句
-- 思路：对不同的薪资进行降序排序，然后利用 LIMIT 子句来获得第二高的薪资
-- 错误：如果没有第二高薪资的员工，则下面的代码会得到 WA
SELECT DISTINCT salary AS 'SecondHighestSalary'
FROM Employee
ORDER BY salary DESC
LIMIT 1 OFFSET 1;

*/

/*

-- 法二：修正法一中的错误

SELECT
(
    SELECT DISTINCT salary
    FROM Employee
    ORDER BY salary DESC
    LIMIT 1 OFFSET 1
) AS 'SecondHighestSalary';

*/

-- 法三：子查询 + LIMIT语句 + IFNULL函数
-- 思路：如果查询结果不为 NULL，则 IFNULL 函数会返回第一个参数，否则返回第二个参数

SELECT IFNULL(
    (
        SELECT DISTINCT salary
        FROM Employee
        ORDER BY salary DESC
        LIMIT 1 OFFSET 1
    ),
    NULL
) AS 'SecondHighestSalary';