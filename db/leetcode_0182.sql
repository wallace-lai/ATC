/*

-- 法一：聚合与分组 + GROUP BY

SELECT email
FROM (
    SELECT Person.email, COUNT(Person.email) as num
    FROM Person
    GROUP BY Person.email
) AS T
WHERE num > 1;

*/

-- 法二：聚合与分组 + GROUP BY + HAVING

SELECT email
FROM Person
GROUP BY email
HAVING COUNT(email) > 1;