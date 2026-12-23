
/**
 * 核心是利用闭包保存一个布尔状态，以记录函数是否已被调用过
 */


/**
 * @param {Function} fn
 * @return {Function}
 */
var once = function(fn) {
    let called = false;

    return function(...args){
        if (called) {
            return undefined;
        }
        called = true;
        return fn(...args);
    }
};