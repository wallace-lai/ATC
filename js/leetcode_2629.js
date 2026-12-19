
/**
 * @param {Function[]} functions
 * @return {Function}
 * 
 * 法一：倒序 for 循环
 */
var compose = function(functions) {
    
	return function(x) {
        let ans = x;
        for (let i = functions.length - 1; i >= 0; i--) {
            ans = functions[i](ans);
        }
        return ans;
    };
};

/**
 * @param {Function[]} functions
 * @return {Function}
 * 
 * 法二：Array.prototype.reduceRight（函数式，最简洁）
 * 思路：reduceRight 本身就是“从右到左”的归约操作，与复合函数的定义天然契合
 */
var compose = function(functions) {
    
	return function(x) {
        return functions.reduceRight(
            (acc, fn) => fn(acc),
            x
        );
    };
};