
/**
 * 这是 JavaScript 入门题，主要考察返回函数（高阶函数）的基本概念。
 */


/**
 * @return {Function}
 */
var createHelloWorld = function() {
    
    return function(...args) {
        return "Hello World";
    }
};