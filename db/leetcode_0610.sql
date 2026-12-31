
-- 法一：CASE WHEN 单次扫描

SELECT x, y, z,
    CASE
        WHEN x + y > z AND x + z > y AND y + z > x THEN 'Yes'
        ELSE 'No'
    END AS 'triangle'
FROM Triangle;

-- 法二：IF 函数（MySQL简洁写法）

SELECT *,
    IF(x + y > z AND x + z > y AND y + z > x, 'Yes', 'No') AS 'triangle'
FROM Triangle;