
-- 法一：子查询 + WHERE + NOT IN 
-- 思路：所有销售员 - 卖给过 RED 公司的销售员

SELECT name
FROM SalesPerson
WHERE sales_id NOT IN (
    SELECT O.sales_id
    FROM Orders O
    JOIN Company C ON O.com_id = C.com_id
    WHERE C.name = 'RED'
);

-- 法二：子查询 + NOT EXISTS

SELECT S.name
FROM SalesPerson S
WHERE NOT EXISTS (
    SELECT 1
    FROM Orders O
    JOIN Company C ON O.com_id = C.com_id
    WHERE O.sales_id = S.sales_id AND C.name = 'RED'
);

-- 法三：多表连接 + LEFT JOIN
-- 思路：先把“卖给过 RED 的销售员”做成一个去重集合，再左连接排除

SELECT S.name
FROM SalesPerson S
LEFT JOIN (
    SELECT DISTINCT O.sales_id
    FROM Orders O
    JOIN Company C ON O.com_id = C.com_id
    WHERE C.name = 'RED'
) R ON S.sales_id = R.sales_id
WHERE R.sales_id IS NULL;

-- 法四：分组与聚合 + HAVING
-- 思路：按销售员分组，统计他卖给 RED 的订单数是否为 0

SELECT S.name
FROM SalesPerson S
LEFT JOIN Orders O ON S.sales_id = O.sales_id
LEFT JOIN Company C ON O.com_id = C.com_id AND C.name = 'RED'
GROUP BY S.sales_id, S.name HAVING COUNT(C.com_id) = 0;