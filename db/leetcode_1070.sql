
-- 法一：多列 IN 子查询
-- 思路：先用子查询求出每个 product_id 的最小 year，
-- 然后利用多列 IN 将 (product_id, year) 作为组合条件，
-- 一次性匹配出所有符合“该产品最早年份”的销售记录。

SELECT
    product_id,
    year AS 'first_year',
    quantity,
    price
FROM Sales
WHERE (product_id, year) IN (
    SELECT product_id, MIN(year)
    FROM Sales
    GROUP BY product_id
);

-- 法二：子查询 + JOIN
-- 思路：先将每个产品的最早年份聚合成一张临时表，再与原 Sales 表进行连接。
-- 连接条件必须同时匹配 product_id 和 year，否则会错误地关联到其他年份

SELECT
    S.product_id,
    F.first_year,
    S.quantity,
    S.price
FROM Sales S
INNER JOIN (
    SELECT product_id, MIN(year) AS 'first_year'
    FROM Sales
    GROUP BY product_id
) F
ON S.product_id = F.product_id AND S.year = F.first_year;

-- 法三：窗口函数 + RANK()
-- 思路：用 RANK() 在每个 product_id 分区内按 year 升序排名，
-- 然后在外层筛选排名为 1 的记录

SELECT
    product_id,
    year AS 'first_year',
    quantity,
    price
FROM (
    SELECT *,
        RANK() OVER (PARTITION BY product_id ORDER BY year) AS 'rnk'
    FROM Sales
) T
WHERE rnk = 1;

-- 法四：自连接

SELECT
    A.product_id,
    A.first_year,
    S.quantity,
    S.price
FROM (
    SELECT product_id, MIN(year) AS 'first_year'
    FROM Sales
    GROUP BY product_id
) A
LEFT JOIN Sales S
ON A.product_id = S.product_id AND A.first_year = S.year;
