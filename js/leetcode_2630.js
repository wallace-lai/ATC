
/**
 * @param {Function} fn
 * @return {Function}
 * 
 * LeetCode 2630（记忆函数 II）是 2623 的进阶版。核心区别在于：参数类型
 * 不再局限于原始值，可能包含对象、数组、函数等引用类型，因此不能再用 
 * JSON.stringify 生成缓存键。题目要求严格遵循 === 的比较语义
 * ——相同引用才算相同输入。
 * 
 * 法一：ID 映射法
 * 思路：为每个参数值分配一个唯一的自增 ID，将参数序列转换为
 * ID 序列，再用字符串（或直接拼接）作为缓存键。这样无论参数是什么类型，
 * 最终都变成了简单的字符串比较，既绕开了引用类型无法序列化的问题，
 * 又保持了 === 的语义
 */
function memoize(fn) {
    const arg2id = new Map();   // 参数值 --> 唯一 id
    const cache = new Map();    // id 组合字符串 --> 计算结果
    let id = 0;

    return function(...args) {
        // 为每个参数分配（或获取）ID
        const key = args.map(
            arg => {
                if (!arg2id.has(arg)) {
                    arg2id.set(arg, id++);
                }
                return arg2id.get(arg);
            }
        ).join('-');    // 用分隔符拼接，避免 "12" 和 "1-2" 混淆

        if (cache.has(key)) {
            return cache.get(key);
        }

        const ans = fn.apply(this, args);
        cache.set(key, ans);
        return ans;
    }
}