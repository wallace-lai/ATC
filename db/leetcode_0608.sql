-- 法一：UNION 分步查询
-- 思路：按照三种节点的定义，分别查出各自的结果，再用 UNION 合并

SELECT id, 'Root' AS 'type'
FROM tree
WHERE p_id IS NULL

UNION

SELECT id, 'Leaf' AS 'type'
FROM tree
WHERE id NOT IN (
    SELECT DISTINCT p_id
    FROM tree
    WHERE p_id IS NOT NULL
) AND p_id IS NOT NULL

UNION

SELECT id, 'Inner' AS 'type'
FROM tree
WHERE id IN (
    SELECT DISTINCT p_id
    FROM tree
    WHERE p_id IS NOT NULL
) AND p_id IS NOT NULL

ORDER BY id;

-- 法二：CASE WHEN 单次扫描
-- 思路：CASE 表达式会按顺序判断条件，一旦满足就返回结果，
-- 因此可以把最特殊的 Root 放在最前，Inner 居中，剩下的全部归为 Leaf

SELECT id,
    CASE
        WHEN p_id IS NULL THEN 'Root'
        WHEN id IN (SELECT p_id FROM tree WHERE p_id IS NOT NULL) THEN 'Inner'
        ELSE 'Leaf'
    END AS 'type'
FROM tree
ORDER BY id;

-- 法三：多表连接 + 自连接
-- 思路：通过自连接判断一个节点是否有孩子：如果 t1.id 能
-- 匹配到 t2.p_id，说明它是某些节点的父节点

SELECT DISTINCT T1.id,
    CASE
        WHEN T1.p_id IS NULL THEN 'Root'
        WHEN T2.p_id IS NOT NULL THEN 'Inner'
        ELSE 'Leaf'
    END AS 'type'
FROM tree T1
LEFT JOIN tree T2 ON T1.id = T2.p_id
ORDER BY T1.id;