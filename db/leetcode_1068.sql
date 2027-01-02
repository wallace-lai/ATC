
-- 法一：LEFT JOIN
-- 思路：从 Sales 表出发进行左连接，确保每一条销售记录都会保留。如果某个 product_id 
-- 在 Product 表中不存在（理论上受外键约束保护，但作为稳健写法），
-- product_name 会显示为 NULL，这符合一般业务查询的预期

SELECT
    P.product_name,
    S.year,
    S.price
FROM Sales S
LEFT JOIN Product P ON S.product_id = P.product_id;

-- 法二：INNER JOIN
-- 思路：如果确认 Sales.product_id 是关联 Product 的外键（本题确实如此），
-- 那么每一条 Sales 记录都必然能在 Product 表中找到对应行。
-- 此时 INNER JOIN 和 LEFT JOIN 的结果完全一致，但 INNER JOIN 语义更简洁

SELECT
    P.product_name,
    S.year,
    S.price
FROM Sales S
INNER JOIN Product P ON S.product_id = P.product_id;