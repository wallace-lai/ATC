
/**
 * 这道题考察的是 JavaScript 中一个非常核心的机制：对象的隐式类型转换。
 * 你需要创建一个 ArrayWrapper 类，当其实例参与 + 运算或作为 String() 
 * 的参数时，能够表现出特定的行为
 */


/**
 * @param {number[]} nums
 * @return {void}
 */
var ArrayWrapper = function(nums) {
    this.nums = nums;
};

/**
 * @return {number}
 */
ArrayWrapper.prototype.valueOf = function() {
    // 当实例参与 + 等运算时，JS 会优先调用 valueOf
    return this.nums.reduce(
        (sum, num) => sum + num, 0
    );
}

/**
 * @return {string}
 */
ArrayWrapper.prototype.toString = function() {
    // 当实例需要转为字符串时（如 String(obj)），JS 会调用 toString
    return `[${this.nums.join(',')}]`;
}