
/**
 * @param {Function} fn
 * @return {Object}
 * 
 * 法一：for ... of + 普通对象
 * 思路：遍历数组，对每个元素计算 key，如果 res[key] 
 * 尚未初始化就创建一个空数组，然后把元素 push 进去
 */
Array.prototype.groupBy = function(fn) {
    const ans = {};
    for (const item of this) {
        const key = fn(item);
        if (!ans[key]) {
            ans[key] = [];
        }
        ans[key].push(item);
    }

    return ans;
};

/**
 * @param {Function} fn
 * @return {Object}
 * 
 * 法一：for ... of + 普通对象
 * 思路：用 reduce 把"累积分组对象"作为累积值，每次处理一个元素时更新它。
 */
Array.prototype.groupBy = function(fn) {
    return this.reduce(
        (acc, item) => {
            const key = fn(item);
            // 用逻辑或保证 acc[key] 存在后再 push
            (acc[key] = acc[key] || []).push(item);
            return acc;
        },
        {}
    );
};