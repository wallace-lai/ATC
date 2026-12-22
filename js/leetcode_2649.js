
/**
 * 核心是用生成器函数配合递归，实现惰性的“中序遍历”。
 * 最简洁的解法利用了 yield* 委托语法，让生成器可以递归地“展开”子数组
 */

/**
 * @param {Array} arr
 * @return {Generator}
 */
var inorderTraversal = function* (arr) {
    for (const element of arr) {
        if (Array.isArray(element)) {
            yield* inorderTraversal(element); // 递归委托给子数组的生成器
        } else {
            yield element;                     // 遇到整数，直接生成
        }
    }
};