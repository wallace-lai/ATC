
-- 法一：OR + IS NULL

SELECT name
FROM Customer
WHERE referee_id IS NULL OR referee_id != 2;

-- 法二：IFNULL / COALESCE

SELECT name
FROM Customer
WHERE IFNULL(referee_id, 0) != 2;

-- 法三：子查询 + NOT IN
-- 注意：这种写法符合直觉，但有一个重要的 NULL 陷阱：如果
-- 子查询的结果集中包含 NULL，NOT IN 会导致整个查询返回空集
-- （因为 x NOT IN (1, 2, NULL) 的结果是 UNKNOWN）。

SELECT name
FROM Customer
WHERE id NOT IN (
    SELECT id
    FROM Customer
    WHERE referee_id = 2
);

-- 法四：关联排除 + NOT EXIST
-- 思路：NOT EXISTS 同样采用排除法，但它对 NULL 是“免疫”的，
-- 不会像 NOT IN 那样因为子查询中的 NULL 而导致意外结果。

SELECT name
FROM Customer t1
WHERE NOT EXISTS (
    SELECT 1
    FROM Customer t2
    WHERE t1.id = t2.id AND t2.referee_id = 2
);