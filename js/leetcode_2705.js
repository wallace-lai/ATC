
/**
 * 题目要求从对象或数组中递归地移除所有“假值”（false, null, 0, "", undefined, NaN），
 * 并保持原有的嵌套结构。这道题的核心是递归遍历，但针对“数组”和“普通对象”
 * 需要做不同的处理。
 */

/**
 * @param {Object|Array} obj
 * @return {Object|Array}
 */
var compactObject = function(obj) {
    // 基准情形：如果输入不是对象（包括 null），直接返回
    if (obj === null || typeof obj !== 'object') {
        return obj;
    }

    // 情形 1：处理数组
    if (Array.isArray(obj)) {
        // 先用 filter(Boolean) 移除假值，再对每个剩余元素递归处理
        return obj.filter(Boolean).map(compactObject);
    }

    // 情形 2：处理普通对象
    const ans = {};
    for (const [key, value] of Object.entries(obj)) {
        // 只保留“真值”属性；如果 value 是对象/数组，递归处理
        if (Boolean(value)) {
            ans[key] = compactObject(value);
        }
    }

    return ans;
};