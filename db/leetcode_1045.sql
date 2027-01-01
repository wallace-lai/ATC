
-- 法一：分组计数 + 子查询
-- 思路：对 Customer 表按 customer_id 分组，统计每个客户购买的不同产品数量，
-- 如果这个数量等于 Product 表中的产品总数，就说明该客户购买了所有产品

SELECT customer_id
FROM Customer
GROUP BY customer_id
HAVING COUNT(DISTINCT product_key) = (
    SELECT COUNT(*) FROM Product
);

-- 法二：窗口函数
-- 思路：直接在每一行上计算出该客户购买的产品总数和产品表总数
-- LeetCode 判定答案错误

WITH customer_counts AS (
    SELECT
        customer_id,
        -- MySQL 9.7 不支持 COUNT(DISTINCT ..)
        -- COUNT(DISTINCT product_key) OVER (PARTITION BY customer_id) AS customer_count,
        COUNT(product_key) OVER (PARTITION BY customer_id) AS customer_count,
        (SELECT COUNT(*) FROM Product) AS total_count
    FROM Customer
)
SELECT DISTINCT customer_id
FROM customer_counts
WHERE customer_count = total_count;