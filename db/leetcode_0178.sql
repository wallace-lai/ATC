/*

-- 法一：窗口函数 + 排名函数 DENSE_RANK

SELECT Scores.score, DENSE_RANK() OVER (
    ORDER BY Scores.score DESC
) AS 'rank'
FROM Scores;

*/

/*
-- 法二：子查询
-- 思路：一个分数的排名取决于大于等于该分数的个数

SELECT S1.score, (
    SELECT COUNT(DISTINCT S2.score)
    FROM Scores S2
    WHERE S2.score >= S1.score
) AS 'rank'
FROM Scores S1
ORDER BY S1.score DESC;

*/

-- 法三：多表连接 + INNER JOIN
-- 思路：和法二一致，但实现方式用的是 INNER JOIN

SELECT S1.score, COUNT(DISTINCT S2.score) AS 'rank'
FROM Scores S1
INNER JOIN Scores S2 ON S1.score <= S2.score
GROUP BY S1.id, S1.score
ORDER BY S1.score DESC;