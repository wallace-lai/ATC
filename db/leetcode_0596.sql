
-- 法一：分组与聚合 + GROUP BY + HAVING
-- 思路：先按课程分组，然后统计每门课中去重后的学生人数，最后
-- 用 HAVING 筛选出人数 ≥ 5 的课程

SELECT class
FROM Courses
GROUP BY class
HAVING COUNT(DISTINCT student) >= 5;

-- 法二：分组与聚合 + GROUP BY + HAVING COUNT
-- 思路：如果确认 (student, class) 是主键，那么同一学生同一课程不可能出现重复行，
-- 此时 COUNT(*) 和 COUNT(DISTINCT student) 的结果完全一致

SELECT class
FROM Courses
GROUP BY class
HAVING COUNT(*) >= 5;

-- 法三：子查询
-- 思路：先得到唯一的选课关系，再对这个去重后的结果进行分组和 HAVING 筛选

SELECT class
FROM (
    SELECT DISTINCT student, class FROM Courses
) AS unique_enrollments
GROUP BY class
HAVING COUNT(*) >= 5;