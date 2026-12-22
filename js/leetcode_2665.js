
/**
 * @param {integer} init
 * @return { increment: Function, decrement: Function, reset: Function }
 * 
 * 法一：利用闭包保存状态
 */
var createCounter = function(init) {
    let count = init;

    return {
        increment: function() {
            count++;
            return count;
        },
        decrement: function() {
            count--;
            return count;
        },
        reset: function() {
            count = init;
            return count;
        }
    };
};