
/**
 * 这道题的核心是按固定步长遍历并切片，
 * 不涉及递归或闭包，而是对数组基本操作的考察。
 */

/**
 * @param {Array} arr
 * @param {number} size
 * @return {Array}
 */
var chunk = function(arr, size) {
    const ans = [];
    for (let i = 0; i < arr.length; i += size) {
        ans.push(arr.slice(i, i + size));
    }
    return ans;
};