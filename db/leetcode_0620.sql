
-- 法一：WHERE过滤 + ORDER BY

SELECT *
FROM Cinema
WHERE description != 'boring' AND id % 2 != 0
ORDER BY rating DESC;

-- 法二：用 MOD() 函数代替 %

SELECT *
FROM Cinema
WHERE description != 'boring' AND MOD(id, 2) = 1
ORDER BY rating DESC;