/*

-- 法一：子查询 + NOT IN
-- 思路：如果一个客户 ID 在 Orders 表中不存在，说明这个客户从未下过订单。
-- 从 Customers 表中将 ID 不在 Orders 表中的用户名称提取出来即可

SELECT Customers.name AS 'Customers'
FROM Customers
WHERE Customers.id NOT IN
(
    SELECT customerId FROM Orders
);

*/

-- 法二：多表连接 + LEFT JOIN
-- 思路：将 Customer 和 Orders 进行 LEFT JOIN，并选择 customerId 为 NULL 的记录

SELECT name AS 'Customers'
FROM Customers
LEFT JOIN Orders ON Customers.id = Orders.customerId
WHERE Orders.customerId IS NULL;