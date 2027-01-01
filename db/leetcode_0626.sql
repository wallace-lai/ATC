
-- 法一：CASE 表达式
-- 思路：直接根据奇偶性和边界条件修改 id
-- 1. 偶数id：与上一位交换，新id = id - 1
-- 2. 奇数id：与下一位交换，新id = id + 1

SELECT
    CASE
        WHEN MOD(id, 2) = 0 THEN id - 1
        WHEN MOD(id, 2) = 1 AND id != (SELECT MAX(id) FROM Seat) THEN id + 1
        ELSE id
    END AS id,
    student
FROM Seat
ORDER BY id;

-- 法二：位运算 + LEFT JOIN
-- 思路：利用位运算公式 (id + 1) ^ 1 - 1 来计算交换后的目标 id
-- 对于连续的 id，这个公式能自动将其映射到配对的位置

SELECT
    S1.id,
    COALESCE(S2.student, S1.student) AS student
FROM Seat S1
LEFT JOIN Seat S2 ON (S1.id + 1) ^ 1 - 1 = S2.id
ORDER BY S1.id;

-- 法三：窗口函数 + RANK()
-- 思路：使用 RANK() 或者 ROW_NUMBER() 来构造新的排序逻辑
-- (id - 1) ^ 1 的取值规律是：id=1 时得 1，id=2 时得 0，id=3 时得 3，
-- id=4 时得 2……再对这个表达式做 RANK() 排序，就自然得到了交换后的新 id

SELECT
    RANK() OVER (ORDER BY (id - 1) ^ 1) AS id,
    student
FROM Seat;

-- 法四：窗口函数 + ROW_NUMBER() + COUNT()
-- 思路：使用 RANK() 或者 ROW_NUMBER() 来构造新的排序逻辑
-- 这里用 ROW_NUMBER() != COUNT(id) OVER () 来判断当前行是否
-- 是最后一行，从而决定奇数 id 是否需要 +1，避免了写子查询取 MAX(id)

SELECT
    CASE
        WHEN id & 1 = 0 THEN id - 1
        WHEN ROW_NUMBER() OVER (ORDER BY id) != COUNT(id) OVER () THEN id + 1
        ELSE id
    END AS id,
    student
FROM Seat
ORDER BY id;
