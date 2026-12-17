
/**
 * @param {Array} arr
 * @param {number} depth
 * @return {Array}
 * 
 * 法一：每次遇到子数组且剩余深度大于 0，就递归调用函数本身，
 * 并将深度减 1，然后把结果“展开”到当前结果中
 */
var flat = function (arr, n) {
    // 递归终止条件：深度为0，无需再扁平化，直接返回当前数组的浅拷贝
    if (n === 0) {
        return arr.slice();
    }

    const ans = [];
    for (const item of arr) {
        if (Array.isArray(item) && n > 0) {
            // 是数组且还有深度可用，递归扁平化后展开结果
            ans.push(...flat(item, n - 1));
        } else {
            // 普通元素，或深度已用完，直接放入结果
            ans.push(item);
        }
    }

    return ans;
};

/**
 * @param {Array} arr
 * @param {number} depth
 * @return {Array}
 * 
 * 法二：法一的迭代版
 * LeetCode 判定当前版本答案错误！
 */
var flat = function (arr, n) {
    // 栈中每个元素是 [当前值, 剩余深度]
    const stack = arr.map(item => [item, n]);
    const ans = [];

    while (stack.length > 0) {
        const [item, d] = stack.pop();

        if (Array.isArray(item) && d > 0) {
            // 将子数组元素逆序压栈，保证弹出时保持原有顺序
            for (let i = item.length - 1; i >= 0; i--) {
                stack.push([item[i], d - 1]);
            }
        } else {
            ans.push(item);
        }
    }

    // 栈是后进先出，最终需要反转结果
    return ans.reverse();
};