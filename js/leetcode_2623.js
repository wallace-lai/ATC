
/**
 * @param {Function} fn
 * @return {Function}
 * 
 * 法一：使用 Map + JSON.stringify 生成缓存键
 * 思路：它利用 Map 存储 键-值 对，并通过 JSON.stringify(args) 将
 * 参数列表序列化为一个唯一的字符串作为键
 */
function memoize(fn) {
    const cache = new Map();

    return function(...args) {
        const key = JSON.stringify(args);
        if (cache.has(key)) {
            return cache.get(key);
        }
        
        const result = fn.apply(this, args);
        cache.set(key, result);
        return result;
    }
}