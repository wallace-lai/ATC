
/**
 * 要求你手动实现 Array.prototype.map 的核心功能，
 * 且不能使用内置的 Array.map 方法。题目的本质是：
 * 遍历数组，对每个元素执行 fn(arr[i], i)，并将
 * 返回值收集到一个长度与原数组相同的新数组中。
 * 与 filter 不同，即使 fn 返回 undefined，该位置也必须保留，
 * 不能被过滤掉
 */

/**
 * @param {number[]} arr
 * @param {Function} fn
 * @return {number[]}
 * 
 * 法一：for 循环
 * 思路：用一个新数组 ans，遍历原数组，把每次 fn 的返回值 push 进去
 */
var map = function(arr, fn) {
    const ans = [];
    for (let i = 0; i < arr.length; i++) {
        ans.push(fn(arr[i], i));
    }
    return ans;
};

/**
 * @param {number[]} arr
 * @param {Function} fn
 * @return {number[]}
 * 
 * 法二：for 循环 + new Array(n) 预分配
 */
var map = function(arr, fn) {
    const ans = new Array(arr.length);
    for (let i = 0; i < arr.length; i++) {
        ans[i] = fn(arr[i], i);
    }
    return ans;
};

/**
 * @param {number[]} arr
 * @param {Function} fn
 * @return {number[]}
 * 
 * 法三：forEach 循环
 */
var map = function(arr, fn) {
    const ans = new Array(arr.length);
    arr.forEach(
        (item, index) => {
            ans[index] = fn(item, index);
        }
    );
    return ans;
};