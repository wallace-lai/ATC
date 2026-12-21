
/**
 * LeetCode 2648（生成斐波那契数列）的核心解法，
 * 是利用 JavaScript 的生成器函数（function*）和无限循环，
 * 实现一个惰性求值的无限序列。
 */

/**
 * @return {Generator<number>}
 */
var fibGenerator = function*() {
    let [a, b] = [0, 1]; // 初始化前两个斐波那契数
    
    while (true) {
        yield a;           // 生成当前的斐波那契数
        [a, b] = [b, a + b]; // 更新状态：a 变为 b，b 变为 a+b
    }
};