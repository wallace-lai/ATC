
/**
 * @param {number} n
 * @return {Function} counter
 * 
 * 法一：匿名函数
 */
var createCounter = function(n) {
    return function() {
        return n++;
    };
};

/**
 * @param {number} n
 * @return {Function} counter
 * 
 * 法一：定义独立状态变量
 */
var createCounter = function(n) {
    let count = n;
    return function() {
        return count++;
    };
};