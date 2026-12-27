
/**
 * 核心是利用 JavaScript 的 setTimeout 安排延迟执行，
 * 并返回一个通过闭包引用该定时器 ID 的取消函数，
 * 在需要时调用 clearTimeout 将其取消
 */

/**
 * @param {Function} fn
 * @param {Array} args
 * @param {number} t
 * @return {Function}
 */
var cancellable = function(fn, args, t) {
    // 设置定时器，延迟 t 毫秒后以 args 为参数执行 fn
    const timerId = setTimeout(fn, t, ...args);
    
    // 返回取消函数，调用时清除定时器
    return function cancelFn() {
        clearTimeout(timerId);
    };
};