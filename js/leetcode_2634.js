
/**
 * 要求你手动实现 Array.prototype.filter 的核心功能，
 * 且不能使用内置的 Array.filter 方法。题目的本质是遍历数组，
 * 对每个元素执行 fn(arr[i], i)，并将返回值为真值（truthy） 
 * 的元素收集到一个新数组中
 */

/**
 * @param {number[]} arr
 * @param {Function} fn
 * @return {number[]}
 * 
 * 法一：for 循环
 */
var filter = function(arr, fn) {
    const ans = [];
    for (let i = 0; i < arr.length; i++) {
        if (fn(arr[i], i)) {
            ans.push(arr[i]);
        }
    }

    return ans;
};

/**
 * @param {number[]} arr
 * @param {Function} fn
 * @return {number[]}
 * 
 * 法二：forEach
 */
var filter = function(arr, fn) {
    const ans = [];
    arr.forEach(
        (item, index) => {
            if (fn(item, index)) {
                ans.push(item);
            }
        }
    );

    return ans;
};