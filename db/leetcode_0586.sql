
-- 法一：分组与聚合 + COUNT + 排序
-- 思路：按客户分组，数一下每人的订单数，然后按订单数降序排列，取第一条

-- 注意：它依赖题目“恰好有一个客户订单最多”的条件。如果存在并列第一，
-- LIMIT 1 只会返回其中一人，无法满足进阶要求

SELECT customer_number
FROM Orders
GROUP BY customer_number
ORDER BY COUNT(*) DESC
LIMIT 1;

-- 法二：分组与聚合 + HAVING + 子查询
-- 思路：为了应对进阶问题（并列最多），可以先在子查询中算出“最大订单数”，
-- 然后用 HAVING 筛选出计数等于该最大值的所有客户

SELECT customer_number
FROM Orders
GROUP BY customer_number
HAVING COUNT(*) = (
    SELECT COUNT(*)
    FROM Orders
    GROUP BY customer_number
    ORDER BY COUNT(*) DESC
    LIMIT 1
);

-- 法三：分组与聚合 + HAVING + >= ALL
-- 思路：与解法二类似，只是判断条件从“等于最大值”换成了“大于等于所有其他计数”

SELECT customer_number
FROM Orders
GROUP BY customer_number
HAVING COUNT(*) >= ALL (
    SELECT COUNT(*)
    FROM Orders
    GROUP BY customer_number
);

-- 法四：窗口函数 + DENSE_RANK()
-- 思路：用 DENSE_RANK() 为每个客户按订单数排名，然后在外层筛选排名为 1 的客户

SELECT customer_number
FROM (
    SELECT
        customer_number,
        DENSE_RANK() OVER(ORDER BY COUNT(*) DESC) AS 'rnk'
    FROM Orders
    GROUP BY customer_number
) AS ranked
WHERE rnk = 1;