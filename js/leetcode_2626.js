
/**
 * @param {number[]} nums
 * @param {Function} fn
 * @param {number} init
 * @return {number}
 * 
 * 法一：用一个变量 accum 保存累积值，初始化为 init，然后遍历数组，每次用 fn 更新它
 */
var reduce = function(nums, fn, init) {
    let accum = init;
    for (let i = 0; i < nums.length; i++) {
        accum = fn(accum, nums[i]);
    }
    return accum;
};

/**
 * @param {number[]} nums
 * @param {Function} fn
 * @param {number} init
 * @return {number}
 * 
 * 法二：forEach遍历
 */
var reduce = function(nums, fn, init) {
    nums.forEach(
        (item) => {
            init = fn(init, item);
        }
    );

    return init;
};