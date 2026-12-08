/*

-- 法一：子查询 + NOT IN
-- 思路：分别排除乘客或司机出现在“被封禁用户名单”中的行程

SELECT
    request_at AS Day,
    ROUND(
        SUM(CASE WHEN status IN ('cancelled_by_driver', 'cancelled_by_client') THEN 1 ELSE 0 END)
        / COUNT(*),
        2
    ) AS `Cancellation Rate`
FROM Trips
WHERE request_at BETWEEN '2013-10-01' AND '2013-10-03'
    AND client_id NOT IN (SELECT users_id FROM Users WHERE banned = 'Yes')
    AND driver_id NOT IN (SELECT users_id FROM Users WHERE banned = 'Yes')
GROUP BY request_at;

*/

-- 法二：多表连接
-- 思路：把 Users 表分别以“乘客”和“司机”的角色连接
-- 两次，然后要求两边的 banned 都等于 'No'

SELECT
    T.request_at AS Day,
    ROUND(
        SUM(CASE WHEN T.status = 'cancelled_by_driver' OR T.status = 'cancelled_by_client' THEN 1 ELSE 0 END)
        / COUNT(T.status),
        2
    ) AS `Cancellation Rate`
FROM Trips T
JOIN Users C ON T.client_id = C.users_id
JOIN Users D ON T.driver_id = D.users_id
WHERE C.banned = 'No'
  AND D.banned = 'No'
  AND T.request_at BETWEEN '2013-10-01' AND '2013-10-03'
GROUP BY T.request_at;