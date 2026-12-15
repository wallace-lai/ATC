/**
 * 对于过期的键值对清理，有两种方案：
 * （1）定时器主动清除：在 set 时，为每一个键值对创建一个 setTimeout 定时器，到期后自动从缓存中删除
 * （2）惰性删除：不在后台运行定时器，而是在每次调用 get 或者 count 方法时，检查并清理过期的键值对
 */

var TimeLimitedCache = function() {
    this.cache = new Map();
};

/** 
 * @param {number} key
 * @param {number} value
 * @param {number} duration time until expiration in ms
 * @return {boolean} if un-expired key already existed
 */
TimeLimitedCache.prototype.set = function(key, value, duration) {
    const exist = this.cache.has(key);
    if (exist) {
        // 如果键已存在，清除旧的定时器，防止它误删新值
        clearTimeout(this.cache.get(key).timeout);
    }

    // 创建新定时器，到期后自动删除键
    const timeout = setTimeout(() => this.cache.delete(key), duration);

    // 存储值和定时器ID
    this.cache.set(key, { value, timeout });
    return exist;
};

/** 
 * @param {number} key
 * @return {number} value associated with key
 */
TimeLimitedCache.prototype.get = function(key) {
    return this.cache.has(key) ? this.cache.get(key).value : -1;
};

/** 
 * @return {number} count of non-expired keys
 */
TimeLimitedCache.prototype.count = function() {
    return this.cache.size;
};