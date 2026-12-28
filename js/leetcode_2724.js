
/**
 * 要求根据 fn 对数组元素映射后的值进行排序。关键在于：
 * fn 应该对每个元素只调用一次，避免在比较函数中重复计算
 */

/**
 * @param {Array} arr
 * @param {Function} fn
 * @return {Array}
 */
var sortBy = function(arr, fn) {
    return arr
        .map((value, index) => ({ value, mapped: fn(value) }))
        .sort((a, b) => a.mapped - b.mapped)
        .map(item => item.value);
};