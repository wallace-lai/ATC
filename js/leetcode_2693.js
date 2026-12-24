
/**
 * @param {Object} context
 * @param {Array} args
 * @return {null|boolean|number|string|Array|Object}
 * 
 * 法一：使用 apply
 */
Function.prototype.callPolyfill = function(context, ...args) {
    return this.apply(context, args);
}

/**
 * @param {Object} context
 * @param {Array} args
 * @return {null|boolean|number|string|Array|Object}
 * 
 * 法二：临时属性 + Symbol
 */
Function.prototype.callPolyfill = function(context, ...args) {
    // 处理 context 为 null/undefined 的情况
    const obj = context == null ? globalThis : Object(context);

    // 用 Symbol 作为临时键，防止与对象原有属性冲突
    const key = Symbol();
    obj[key] = this;

    try {
        return obj[key](...args);
    } finally {
        delete obj[key];
    }
}