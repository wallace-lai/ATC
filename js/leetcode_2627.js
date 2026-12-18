
/**
 * @param {Function} fn
 * @param {number} t milliseconds
 * @return {Function}
 * 
 * 法一：标准计时器法
 * 思路：利用闭包保存一个定时器 ID，每次调用时
 * 先 clearTimeout 取消上一次的延迟，再设置新的 setTimeout
 */
var debounce = function(fn, t) {
    // 闭包变量，保存当前定时器 ID
    let timer = null;

    return function(...args) {
        // 1. 如果上一次定时器还在等待，取消它
        if (timer !== null) {
            clearTimeout(timer);
        }

        // 2. 重新设置定时器，t 毫秒后执行 fn
        timer = setTimeout(
            () => {
                fn(...args);
            },
            t
        );
    };
};