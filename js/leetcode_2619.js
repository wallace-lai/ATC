
/**
 * @return {null|boolean|number|string|Array|Object}
 * 
 * 法一：下标访问法
 */
Array.prototype.last = function() {
    return this.length ? this[this.length - 1] : -1;
};


/**
 * @return {null|boolean|number|string|Array|Object}
 * 
 * 法二：at 方法
 */
Array.prototype.last = function() {
    if (!this.length) {
        return -1;
    }
    return this.at(-1);
};