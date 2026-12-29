
/**
 * 核心是：函数需要立即执行一次，然后每隔 t 毫秒重复执行，直到调用取消函数。
 * 最直接的解法是使用 JavaScript 内置的 setInterval 和 clearInterval。
 */

/**
 * @param {Function} fn
 * @param {Array} args
 * @param {number} t
 * @return {Function}
 */
var cancellable = function(fn, args, t) {
    // 1. 立即执行一次
    fn(...args);

    // 2. 设置间隔重复执行，并保存定时器 ID
    const timerId = setInterval(() => fn(...args), t);

    // 3. 返回取消函数，利用闭包访问 timerId
    return function cancelFn() {
        clearInterval(timerId);
    }
};