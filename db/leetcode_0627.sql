
-- 法一：CASE WHEN 表达式
-- 思路：利用 CASE 表达式进行条件判断，如果性别是 'm' 则更新为 'f'，否则（即 'f'）更新为 'm'

UPDATE Salary
SET sex =
    CASE sex
        WHEN 'm' THEN 'f'
        ELSE 'm'
    END;

-- 法二：IF 函数（MySQL专用）

UPDATE Salary
SET sex = IF(sex = 'm', 'f', 'm');

-- 法三：ASCII码运算
-- 思路：'m' 的 ASCII 码是 109，'f' 是 102，两者之和为 211。
-- 因此，211 - ASCII(sex) 就能在 'm' 和 'f' 之间自动切换

UPDATE Salary
SET sex = CHAR(211 - ASCII(sex));