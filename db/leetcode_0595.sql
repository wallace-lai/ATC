
-- 法一：WHERE + OR

SELECT name, population, area
FROM World
WHERE area >= 3000000 OR population >= 25000000;

-- 法二：UNION
-- 思路：将两个条件拆成两条独立的 SELECT，再用 UNION 合并结果

SELECT name, population, area FROM World WHERE area >= 3000000

UNION

SELECT name, population, area FROM World WHERE population >= 25000000;